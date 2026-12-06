//! Domain santri. Sekarang: nomor santri dan urutannya (SAN-02); data santri menyusul SAN-01.

mod nomor_santri;
mod tanggal_daftar;

use std::future::Future;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

pub use nomor_santri::{GagalSusunNomor, NomorSantri, NomorSantriTidakValid, URUTAN_TERAKHIR};
pub use tanggal_daftar::{TanggalDaftar, TanggalTidakValid};

#[derive(Debug, thiserror::Error)]
pub enum GagalAmbilUrutan {
    #[error("urutan nomor santri untuk tanggal dan DPD ini sudah habis")]
    Habis,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Penghitung `NNN` per tanggal per DPD (SAN-02). Adaptor database mengambil urutan di dalam
/// transaksi pendaftaran: dua pendaftaran bersamaan tidak pernah mendapat urutan yang sama, dan
/// pendaftaran yang dibatalkan tidak meninggalkan celah.
pub trait RepositoriUrutanNomor {
    fn ambil_berikutnya(
        &self,
        tanggal: &TanggalDaftar,
        kode_dpd: &KodeWilayah,
    ) -> impl Future<Output = Result<u16, GagalAmbilUrutan>> + Send;
}
