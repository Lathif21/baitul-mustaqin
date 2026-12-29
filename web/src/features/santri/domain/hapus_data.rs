//! Hapus data pribadi santri atas permintaan (D-101, hak hapus UU PDP). Ditolak selama santri
//! masih terikat kegiatan yang membutuhkan identitasnya: di pondok, menitip barang, atau berizin.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::santri::domain::KunciSantriLama;

/// Keadaan santri yang menentukan boleh tidaknya datanya dihapus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SantriUntukHapus {
    pub is_izin_aktif: bool,
    pub is_kedatangan_aktif: bool,
    pub is_penitipan_aktif: bool,
    pub foto_path: Option<String>,
    /// Kunci pencocokan impor sebelum dihapus, untuk menolak impor ulang (D-103).
    pub kunci: KunciSantriLama,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PenghalangHapus {
    #[error("santri masih di pondok")]
    KedatanganAktif,
    #[error("barang titipan santri belum diambil")]
    PenitipanAktif,
    #[error("izin santri masih aktif")]
    IzinAktif,
}

impl KodeKesalahan for PenghalangHapus {
    fn kode(&self) -> &'static str {
        match self {
            Self::KedatanganAktif => "hapus_saat_kedatangan_aktif",
            Self::PenitipanAktif => "hapus_saat_penitipan_aktif",
            Self::IzinAktif => "hapus_saat_izin_aktif",
        }
    }
}

pub fn periksa_hapus(santri: &SantriUntukHapus) -> Result<(), PenghalangHapus> {
    if santri.is_kedatangan_aktif {
        return Err(PenghalangHapus::KedatanganAktif);
    }
    if santri.is_penitipan_aktif {
        return Err(PenghalangHapus::PenitipanAktif);
    }
    if santri.is_izin_aktif {
        return Err(PenghalangHapus::IzinAktif);
    }
    Ok(())
}

/// Hapus data pribadi oleh Admin; santri yang sudah dihapus lunak tidak ditemukan.
pub trait RepositoriHapusSantri {
    /// Izin aktif dihitung pada `pada`, karena kedaluwarsa tidak disimpan.
    fn untuk_hapus(
        &self,
        id: &str,
        pada: SystemTime,
    ) -> impl Future<Output = Result<Option<SantriUntukHapus>, GalatPenyimpanan>> + Send;

    /// Mengosongkan data pribadi santri dan alamat domisilinya, lalu menghapusnya lunak.
    fn hapus_data_pribadi(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "hapus_data_tests.rs"]
mod tests;
