//! Admin mengubah data santri (D-100, hak koreksi UU PDP). Dijalankan di dalam satu transaksi
//! bersama lognya; foto baru dihapus lagi bila penyimpanan gagal, dan foto lama dikembalikan agar
//! handler menghapusnya setelah transaksi berhasil.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::santri::domain::{
    DataSantriDiubah, GalatBidang, PenyimpanFoto, RepositoriUbahSantri, UbahanSah, UbahanSantri,
    periksa_ubahan,
};

#[derive(Debug, thiserror::Error)]
pub enum GagalUbahSantri {
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    #[error("isian santri tidak sah: {0:?}")]
    Isian(Vec<GalatBidang>),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalUbahSantri {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::Isian(_) => "isian_santri_tidak_sah",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

pub struct IsianUbahSantri {
    pub santri_id: String,
    pub data: DataSantriDiubah,
}

/// Foto lama yang diganti, untuk dihapus setelah transaksi berhasil.
#[derive(Debug, PartialEq, Eq)]
pub struct HasilUbahSantri {
    pub foto_lama: Option<String>,
}

pub struct PortUbahSantri<R, F, L> {
    pub santri: R,
    pub foto: F,
    pub log: L,
}

pub struct UbahDataSantri<R, F, L> {
    port: PortUbahSantri<R, F, L>,
}

impl<R, F, L> UbahDataSantri<R, F, L>
where
    R: RepositoriUbahSantri,
    F: PenyimpanFoto,
    L: PencatatAktivitas,
{
    pub fn new(port: PortUbahSantri<R, F, L>) -> Self {
        Self { port }
    }

    pub async fn jalankan(
        &self,
        isian: &IsianUbahSantri,
        konteks: &KonteksAksi,
    ) -> Result<HasilUbahSantri, GagalUbahSantri> {
        let santri = self.port.santri.untuk_ubah(&isian.santri_id).await?;
        let santri = santri.ok_or(GagalUbahSantri::SantriTidakDitemukan)?;
        let hari_ini = Tanggal::wib_pada(konteks.waktu);
        let sah = periksa_ubahan(&isian.data, &santri, hari_ini).map_err(GagalUbahSantri::Isian)?;
        let foto_baru = match &isian.data.foto {
            Some(isi) => Some(self.port.foto.simpan(isi).await?),
            None => None,
        };
        let hasil = self
            .simpan(&ubahan(isian, sah, foto_baru.clone()), konteks)
            .await;
        if let (Err(_), Some(path)) = (&hasil, &foto_baru) {
            // Galat simpan yang dilaporkan; galat hapus tidak boleh menutupinya.
            self.port.foto.hapus(path).await.ok();
        }
        hasil?;
        Ok(HasilUbahSantri {
            foto_lama: foto_baru.and(santri.foto_path),
        })
    }

    async fn simpan(
        &self,
        ubahan: &UbahanSantri,
        konteks: &KonteksAksi,
    ) -> Result<(), GagalUbahSantri> {
        self.port.santri.simpan_ubahan(ubahan).await?;
        let entitas = Some(Entitas::santri(&ubahan.santri_id));
        let entri = EntriLog::baru(konteks, Aksi::SantriDiubah, entitas);
        Ok(self.port.log.catat(&entri).await?)
    }
}

fn ubahan(isian: &IsianUbahSantri, data: UbahanSah, foto_path: Option<String>) -> UbahanSantri {
    UbahanSantri {
        santri_id: isian.santri_id.clone(),
        data,
        jenis_kelamin: isian.data.jenis_kelamin,
        tanggal_lahir: isian.data.tanggal_lahir,
        foto_path,
    }
}

#[cfg(test)]
#[path = "ubah_data_santri_tests.rs"]
mod tests;
