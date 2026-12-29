//! Memulai impor dan membaca file di antrean latar (IMP-01, D-64).

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::impor::domain::{
    AntreanImpor, BarisTerbaca, BatchBaru, HasilBaris, PembacaLembar, PenyimpanFileImpor,
    RepositoriImpor, Sel, baca_baris, normalkan,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

/// Baris disimpan per kelompok, agar halaman kemajuan bergerak selama file dibaca.
const UKURAN_KELOMPOK: usize = 200;

#[derive(Debug, thiserror::Error)]
pub enum GagalImpor {
    #[error("impor harus dimulai oleh pengguna yang login")]
    TanpaPengguna,
    #[error("batch impor tidak ditemukan")]
    BatchTidakDitemukan,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalImpor {
    fn kode(&self) -> &'static str {
        match self {
            Self::TanpaPengguna => "pengguna_tidak_dikenal",
            Self::BatchTidakDitemukan => "batch_impor_tidak_ditemukan",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

pub struct FileUnggahan {
    pub nama_file: String,
    pub isi: Vec<u8>,
}

/// Adaptor yang dipakai saat memulai impor, dikelompokkan agar konstruktor satu parameter.
pub struct PortMulaiImpor<F, R, L, A> {
    pub file: F,
    pub impor: R,
    pub log: L,
    pub antrean: A,
}

/// Menyimpan file di disk privat, membuat batch, mencatat log, lalu mengirim job pembaca.
/// Dijalankan di dalam transaksi; file dihapus lagi bila langkah berikutnya gagal.
pub struct MulaiImpor<F, R, L, A> {
    port: PortMulaiImpor<F, R, L, A>,
}

impl<F, R, L, A> MulaiImpor<F, R, L, A>
where
    F: PenyimpanFileImpor,
    R: RepositoriImpor,
    L: PencatatAktivitas,
    A: AntreanImpor,
{
    pub fn new(port: PortMulaiImpor<F, R, L, A>) -> Self {
        Self { port }
    }

    pub async fn jalankan(
        &self,
        unggahan: &FileUnggahan,
        konteks: &KonteksAksi,
    ) -> Result<String, GagalImpor> {
        let oleh = konteks
            .pengguna_id
            .clone()
            .ok_or(GagalImpor::TanpaPengguna)?;
        let path = self.port.file.simpan(&unggahan.isi).await?;
        let batch = BatchBaru {
            nama_file: unggahan.nama_file.clone(),
            file_path: path.clone(),
            oleh,
        };
        let hasil = self.catat_dan_kirim(&batch, konteks).await;
        if hasil.is_err() {
            self.port.file.hapus(&path).await?;
        }
        hasil
    }

    async fn catat_dan_kirim(
        &self,
        batch: &BatchBaru,
        konteks: &KonteksAksi,
    ) -> Result<String, GagalImpor> {
        let id = self.port.impor.buat(batch).await?;
        let entitas = Some(Entitas::impor_batch(&id));
        let entri = EntriLog::baru(konteks, Aksi::ImporDimulai, entitas);
        self.port.log.catat(&entri).await?;
        self.port.antrean.kirim_baca(&id).await?;
        Ok(id)
    }
}

/// Isi job antrean: membaca semua baris file batch, menyimpannya, lalu menghapus file
/// (PRIV-05). Aman diulang: baris lama batch dihapus dulu, dan batch yang filenya sudah
/// dibaca dilewati.
pub struct BacaFileImpor<F, R, P> {
    file: F,
    impor: R,
    lembar: P,
}

impl<F, R, P> BacaFileImpor<F, R, P>
where
    F: PenyimpanFileImpor,
    R: RepositoriImpor,
    P: PembacaLembar,
{
    pub fn new(file: F, impor: R, lembar: P) -> Self {
        Self {
            file,
            impor,
            lembar,
        }
    }

    pub async fn jalankan(&self, batch_id: &str, hari_ini: Tanggal) -> Result<(), GagalImpor> {
        let batch = self.impor.batch(batch_id).await?;
        let batch = batch.ok_or(GagalImpor::BatchTidakDitemukan)?;
        let Some(path) = batch.file_path else {
            return Ok(());
        };
        let isi = self.file.baca(&path).await?;
        match self.lembar.baca(&isi) {
            Ok(lembar) => {
                let terbaca = baca_lembar(&lembar, hari_ini);
                self.simpan_semua(batch_id, &terbaca).await?;
            }
            Err(galat) => self.impor.gagal(batch_id, galat.kode()).await?,
        }
        self.file.hapus(&path).await?;
        Ok(self.impor.selesai_baca(batch_id).await?)
    }

    async fn simpan_semua(
        &self,
        batch_id: &str,
        lembar: &LembarTerbaca,
    ) -> Result<(), GalatPenyimpanan> {
        self.impor.mulai_baca(batch_id, lembar.jumlah_baris).await?;
        for kelompok in lembar.baris.chunks(UKURAN_KELOMPOK) {
            self.impor.simpan_baris(batch_id, kelompok).await?;
        }
        Ok(())
    }
}

/// Semua baris lembar; `jumlah_baris` ikut menghitung baris kosong yang dilewati.
struct LembarTerbaca {
    jumlah_baris: u32,
    baris: Vec<BarisTerbaca>,
}

fn baca_lembar(lembar: &[Vec<Sel>], hari_ini: Tanggal) -> LembarTerbaca {
    LembarTerbaca {
        jumlah_baris: u32::try_from(lembar.len()).unwrap_or(u32::MAX),
        baris: (1..)
            .zip(lembar)
            .filter_map(|(nomor_baris, sel)| baris_terbaca(nomor_baris, sel, hari_ini))
            .collect(),
    }
}

/// Baris kosong tidak disimpan; baris yang terbaca langsung dinormalisasi (IMP-02).
fn baris_terbaca(nomor_baris: u32, sel: &[Sel], hari_ini: Tanggal) -> Option<BarisTerbaca> {
    let normal = baca_baris(sel, hari_ini)
        .and_then(|lama| lama.map(|lama| normalkan(lama, hari_ini)).transpose())
        .transpose()?;
    let hasil = match normal {
        Ok(normal) => HasilBaris::Terbaca(Box::new(normal)),
        Err(alasan) => HasilBaris::Gagal(alasan),
    };
    Some(BarisTerbaca { nomor_baris, hasil })
}

#[cfg(test)]
#[path = "impor_tests.rs"]
mod tests;
