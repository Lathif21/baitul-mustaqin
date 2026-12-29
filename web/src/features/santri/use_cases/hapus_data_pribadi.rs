//! Admin menghapus data pribadi santri atas permintaan (D-101, hak hapus UU PDP). Dijalankan di
//! dalam satu transaksi bersama lognya; foto dikembalikan agar handler menghapusnya setelah
//! transaksi berhasil.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::santri::domain::{
    PenghalangHapus, RepositoriHapusSantri, RepositoriKunciDihapus, periksa_hapus,
};

#[derive(Debug, thiserror::Error)]
pub enum GagalHapusSantri {
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    #[error(transparent)]
    Ditolak(#[from] PenghalangHapus),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalHapusSantri {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::Ditolak(penghalang) => penghalang.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Foto santri, untuk dihapus dari disk setelah transaksi berhasil.
#[derive(Debug, PartialEq, Eq)]
pub struct HasilHapusSantri {
    pub foto_lama: Option<String>,
}

pub struct HapusDataPribadi<R, K, L> {
    santri: R,
    kunci: K,
    log: L,
}

impl<R, K, L> HapusDataPribadi<R, K, L>
where
    R: RepositoriHapusSantri,
    K: RepositoriKunciDihapus,
    L: PencatatAktivitas,
{
    pub fn new(santri: R, kunci: K, log: L) -> Self {
        Self { santri, kunci, log }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        konteks: &KonteksAksi,
    ) -> Result<HasilHapusSantri, GagalHapusSantri> {
        let santri = self.santri.untuk_hapus(santri_id, konteks.waktu).await?;
        let santri = santri.ok_or(GagalHapusSantri::SantriTidakDitemukan)?;
        periksa_hapus(&santri)?;
        // D-103: kunci impor disimpan sebelum datanya hilang, di transaksi yang sama.
        self.kunci.simpan(&santri.kunci).await?;
        self.santri.hapus_data_pribadi(santri_id).await?;
        let entitas = Some(Entitas::santri(santri_id));
        let entri = EntriLog::baru(konteks, Aksi::DataSantriDihapus, entitas);
        self.log.catat(&entri).await?;
        Ok(HasilHapusSantri {
            foto_lama: santri.foto_path,
        })
    }
}

#[cfg(test)]
#[path = "hapus_data_pribadi_tests.rs"]
mod tests;
