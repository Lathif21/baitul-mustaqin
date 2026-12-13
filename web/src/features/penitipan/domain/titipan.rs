//! Penitipan barang saat scan masuk dan pengambilannya saat scan keluar (TTP-01, TTP-03, D-78,
//! D-79). Penitipan boleh tidak ada; bila ada, berisi minimal satu barang dan satu loker.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::JenisKelamin;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarangBaru {
    pub id: String,
    pub jenis_barang_id: String,
    pub jumlah: u32,
    pub keterangan: Option<String>,
}

/// Penitipan seperti dicatat pos; ID dan kode tanda terima dibuat perangkat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PenitipanBaru {
    pub id: String,
    pub loker_id: String,
    pub kode_tanda_terima: String,
    pub barang: Vec<BarangBaru>,
}

/// Penitipan yang siap disimpan untuk satu kedatangan; jenis barang sudah memakai ID server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitipanKedatangan {
    pub kedatangan_id: String,
    pub dititipkan_at: SystemTime,
    pub penitipan: PenitipanBaru,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaraAmbil {
    TandaTerima,
    /// Tanda terima hilang; dikonfirmasi dengan QR kartu santri (D-28).
    KartuSantri,
}

impl CaraAmbil {
    pub fn kode(self) -> &'static str {
        match self {
            Self::TandaTerima => "tanda_terima",
            Self::KartuSantri => "kartu_santri",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        [Self::TandaTerima, Self::KartuSantri]
            .into_iter()
            .find(|cara| cara.kode() == kode)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pengambilan {
    pub penitipan_id: String,
    pub cara_ambil: CaraAmbil,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PengambilanPada {
    pub pengambilan: Pengambilan,
    pub diambil_at: SystemTime,
}

pub trait RepositoriPenitipan {
    fn jenis_kelamin_loker(
        &self,
        loker_id: &str,
    ) -> impl Future<Output = Result<Option<JenisKelamin>, GalatPenyimpanan>> + Send;

    fn is_kode_tanda_terima_dipakai(
        &self,
        kode: &str,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;

    fn simpan(
        &self,
        titipan: &TitipanKedatangan,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// ID penitipan yang belum diambil untuk kedatangan itu.
    fn aktif_untuk(
        &self,
        kedatangan_id: &str,
    ) -> impl Future<Output = Result<Option<String>, GalatPenyimpanan>> + Send;

    fn ambil(
        &self,
        pengambilan: &PengambilanPada,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}
