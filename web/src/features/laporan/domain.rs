//! Domain laporan Excel (LAP-01 s.d. LAP-04, D-33, D-88): periode, isi lembar, dan port data.

mod buku;
mod daerah;
mod filter_daerah;
mod penitipan;
mod periode;
mod pusat;
mod riwayat_kamar;

pub use buku::{Buku, Lembar, Sel};
pub use daerah::{AlamatLaporan, SantriDaerah, buku_daerah};
pub use filter_daerah::{FilterDaerah, FilterDaerahTidakSah};
pub use penitipan::{
    BarangLaporan, BarisLoker, KejadianLaporan, PemakaiLoker, PenitipanLaporan, buku_penitipan,
};
pub use periode::{BulanTidakSah, Periode, iso};
pub use pusat::{KedatanganPusat, buku_pusat, label_jenis_kelamin, label_status};
pub use riwayat_kamar::buku_riwayat_kamar;

use std::future::Future;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::RentangWaktu;

/// Data yang diminta Laporan Daerah dari penyimpanan.
#[derive(Clone, Copy, Debug)]
pub struct KueriDaerah<'a> {
    pub filter: &'a FilterDaerah,
    pub rentang: Option<RentangWaktu>,
    pub cakupan: &'a CakupanWilayah,
}

/// Santri Laporan Daerah (LAP-02), santri yang dihapus tidak ikut. Dengan rentang, kab/kota
/// dicocokkan dengan domisili saat kedatangan (D-13), dan DPD hanya melihat santri yang domisili
/// terkininya di kab/kota DPD (AUTH-03).
pub trait RepositoriLaporanDaerah {
    fn santri(
        &self,
        kueri: &KueriDaerah<'_>,
    ) -> impl Future<Output = Result<Vec<SantriDaerah>, GalatPenyimpanan>> + Send;
}

/// Loker dan penitipan Laporan Penitipan (LAP-03); santri yang dihapus tidak ikut.
pub trait RepositoriLaporanPenitipan {
    /// Semua loker urut kode, satu baris per penitipan aktif bila terisi.
    fn loker(&self) -> impl Future<Output = Result<Vec<BarisLoker>, GalatPenyimpanan>> + Send;

    /// Penitipan yang dititipkan dalam rentang, urut waktu titip.
    fn penitipan(
        &self,
        rentang: &RentangWaktu,
    ) -> impl Future<Output = Result<Vec<PenitipanLaporan>, GalatPenyimpanan>> + Send;
}

/// Kedatangan yang masuk dalam rentang, santri yang dihapus tidak ikut (LAP-01).
pub trait RepositoriLaporanPusat {
    fn kedatangan(
        &self,
        rentang: &RentangWaktu,
    ) -> impl Future<Output = Result<Vec<KedatanganPusat>, GalatPenyimpanan>> + Send;
}
