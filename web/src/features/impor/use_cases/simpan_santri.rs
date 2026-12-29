//! Menyimpan satu baris data lama menjadi santri (IMP-04 s.d. IMP-06, D-70). Dijalankan job
//! penyimpan di dalam satu transaksi per baris, jadi baris yang sudah disimpan tidak diulang.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::dpd::domain::RepositoriDpd;
use crate::features::impor::domain::{
    AlasanGagal, BarisDisimpan, BarisNormal, BarisSiap, HasilSimpan, RepositoriSimpanImpor,
    TandaLama, alasan_perlu_cek, calon_nik, kedatangan_lama, kunci_baris, susun_santri,
};
use crate::features::nik::domain::Nik;
use crate::features::santri::domain::{
    GagalSimpanSantri, GagalSusunNomor, NomorSantri, RepositoriKunciDihapus, RepositoriSantriLama,
    RepositoriUrutanNomor,
};
use crate::features::santri::use_cases::{BuatNomorSantri, GagalBuatNomor};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah};

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanImpor {
    #[error("batch impor tidak ditemukan")]
    TidakDitemukan,
    #[error("batch impor belum selesai dibaca atau sudah disimpan")]
    BelumSiap,
    #[error("masih ada kab/kota yang belum cocok")]
    KabkotaBelumCocok,
    #[error("batch impor sudah disimpan")]
    SudahDisimpan,
    #[error(transparent)]
    Nomor(GagalSusunNomor),
    #[error(transparent)]
    Santri(#[from] GagalSimpanSantri),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalSimpanImpor {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "batch_impor_tidak_ditemukan",
            Self::BelumSiap => "impor_belum_siap",
            Self::KabkotaBelumCocok => "kabkota_belum_cocok",
            Self::SudahDisimpan => "impor_sudah_disimpan",
            Self::Nomor(galat) => galat.kode(),
            Self::Santri(GagalSimpanSantri::NikSudahDipakai) => "nik_sudah_dipakai",
            Self::Santri(GagalSimpanSantri::Penyimpanan(galat)) | Self::Penyimpanan(galat) => {
                galat.kode()
            }
        }
    }
}

impl From<GagalBuatNomor> for GagalSimpanImpor {
    fn from(galat: GagalBuatNomor) -> Self {
        match galat {
            GagalBuatNomor::Susun(galat) => Self::Nomor(galat),
            GagalBuatNomor::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Adaptor penyimpan baris, dikelompokkan agar konstruktor tetap satu parameter.
pub struct PortSimpanBaris<W, R, D, S, I, K> {
    pub wilayah: W,
    pub nomor: BuatNomorSantri<R>,
    pub dpd: D,
    pub santri: S,
    pub impor: I,
    /// Kunci santri yang data pribadinya dihapus (D-103).
    pub kunci: K,
}

pub struct SimpanBarisLama<W, R, D, S, I, K> {
    port: PortSimpanBaris<W, R, D, S, I, K>,
}

impl<W, R, D, S, I, K> SimpanBarisLama<W, R, D, S, I, K>
where
    W: RepositoriWilayah,
    R: RepositoriUrutanNomor,
    D: RepositoriDpd,
    S: RepositoriSantriLama,
    I: RepositoriSimpanImpor,
    K: RepositoriKunciDihapus,
{
    pub fn new(port: PortSimpanBaris<W, R, D, S, I, K>) -> Self {
        Self { port }
    }

    pub async fn jalankan(
        &self,
        baris: &BarisSiap,
        hari_ini: Tanggal,
    ) -> Result<(), GagalSimpanImpor> {
        let hasil = match &baris.kode_kabkota {
            None => HasilSimpan::Gagal(AlasanGagal::KabkotaKosong),
            Some(kabkota) => {
                let normal = &baris.normal;
                let berkabkota = BarisBerkabkota {
                    normal,
                    kabkota,
                    hari_ini,
                };
                self.simpan(&berkabkota).await?
            }
        };
        let disimpan = BarisDisimpan {
            baris_id: baris.id.clone(),
            hasil,
        };
        Ok(self.port.impor.catat_baris(&disimpan).await?)
    }

    /// Baris yang sama dengan santri dari impor sebelumnya melengkapi santri itu (IMP-07).
    async fn simpan(&self, baris: &BarisBerkabkota<'_>) -> Result<HasilSimpan, GagalSimpanImpor> {
        let kunci = kunci_baris(baris.normal);
        if self.port.kunci.is_dihapus(&kunci).await? {
            return Ok(HasilSimpan::Gagal(AlasanGagal::DataPribadiDihapus));
        }
        if let Some(ada) = self.port.santri.cari_sama(&kunci).await? {
            return self.perbarui(baris, &ada).await;
        }
        let tanda = TandaLama {
            nomor: self.nomor_untuk(baris).await?,
            ..self.tandai(baris).await?
        };
        let (santri_id, tanda) = self.simpan_santri(baris.normal, tanda).await?;
        let is_bernomor = tanda.nomor.is_some();
        let alasan = alasan_perlu_cek(is_bernomor, tanda.kedatangan, tanda.nik.is_some());
        Ok(HasilSimpan::tersimpan(santri_id, alasan))
    }

    /// Nomor dari tanggal masuk dan kab/kota (IMP-04); kosong tanpa tanggal masuk.
    async fn nomor_untuk(
        &self,
        baris: &BarisBerkabkota<'_>,
    ) -> Result<Option<NomorSantri>, GagalSimpanImpor> {
        let Some(masuk) = baris.normal.lama.tanggal_masuk else {
            return Ok(None);
        };
        Ok(Some(self.port.nomor.jalankan(&masuk, baris.kabkota).await?))
    }

    /// Semua tanda selain nomor; DPD pendaftar dari kab/kota (D-60).
    async fn tandai(&self, baris: &BarisBerkabkota<'_>) -> Result<TandaLama, GagalSimpanImpor> {
        let (normal, kabkota) = (baris.normal, baris.kabkota);
        let dpd = self.port.dpd.temukan_untuk(kabkota).await?;
        Ok(TandaLama {
            kode_kabkota: kabkota.clone(),
            nik: self.nik_sah(normal).await?,
            nomor: None,
            dpd_pendaftar_id: dpd.map(|dpd| dpd.id),
            kedatangan: kedatangan_lama(normal, baris.hari_ini),
            hari_ini: baris.hari_ini,
        })
    }

    /// NIK lama yang lolos NIK-01: bagian data yang diketahui cocok dan kecamatannya ada.
    async fn nik_sah(&self, normal: &BarisNormal) -> Result<Option<Nik>, GalatPenyimpanan> {
        let Some(nik) = calon_nik(normal) else {
            return Ok(None);
        };
        let kecamatan = self.port.wilayah.temukan(nik.kode_kecamatan()).await?;
        Ok(kecamatan.is_some().then_some(nik))
    }

    /// NIK yang sudah dipakai santri lain (NIK-02) disimpan sebagai identitas lama (IMP-06);
    /// tanda yang dikembalikan adalah yang benar-benar tersimpan.
    async fn simpan_santri(
        &self,
        normal: &BarisNormal,
        tanda: TandaLama,
    ) -> Result<(String, TandaLama), GagalSimpanImpor> {
        let santri = &self.port.santri;
        match santri.simpan_lama(&susun_santri(normal, &tanda)).await {
            Ok(id) => Ok((id, tanda)),
            Err(GagalSimpanSantri::NikSudahDipakai) if tanda.nik.is_some() => {
                let tanda = TandaLama { nik: None, ..tanda };
                let id = santri.simpan_lama(&susun_santri(normal, &tanda)).await?;
                Ok((id, tanda))
            }
            Err(galat) => Err(galat.into()),
        }
    }
}

/// Baris yang kab/kotanya sudah cocok, dengan tanggal impor dijalankan.
#[derive(Clone, Copy)]
pub(super) struct BarisBerkabkota<'a> {
    pub normal: &'a BarisNormal,
    pub kabkota: &'a KodeWilayah,
    pub hari_ini: Tanggal,
}

#[path = "perbarui_santri.rs"]
mod perbarui;

#[cfg(test)]
#[path = "simpan_santri_tests.rs"]
mod tests;
