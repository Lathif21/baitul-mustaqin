//! Domain izin DPD: syarat penerbitan (IZN-01, NIK-03), status dan kedaluwarsa (IZN-02), jeda
//! (OP-02), dan daftar izin (IZN-03).

mod jeda;
mod penerbitan;
mod status;

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;

pub use jeda::peringatan_jeda;
pub use penerbitan::{IzinDitolak, KondisiPenerbitan, periksa_penerbitan};
pub use status::{MASA_BERLAKU, StatusIzin, StatusTersimpan, kedaluwarsa_untuk};

/// Izin per halaman daftar izin.
pub const UKURAN_HALAMAN_IZIN: u32 = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IzinAktif {
    pub id: String,
    pub diterbitkan_at: SystemTime,
    pub kedaluwarsa_at: SystemTime,
}

/// Santri yang diminta izinnya, seperlunya untuk formulir dan pemeriksaan.
#[derive(Clone, PartialEq, Eq)]
pub struct SantriIzin {
    pub id: String,
    pub nomor: Option<String>,
    pub nama: String,
    pub nama_kabkota: Option<String>,
    pub is_nik_valid: bool,
    pub dpd_id: Option<String>,
    pub izin_aktif: Option<IzinAktif>,
}

/// Kedatangan santri yang dibutuhkan penerbitan: sedang di pondok, dan waktu scan keluar terakhir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeadaanKedatangan {
    pub is_di_pondok: bool,
    pub keluar_terakhir: Option<SystemTime>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IzinBaru {
    pub santri_id: String,
    pub dpd_id: String,
    pub diterbitkan_oleh: Option<String>,
    pub diterbitkan_at: SystemTime,
    pub kedaluwarsa_at: SystemTime,
}

/// Izin yang akan dibatalkan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IzinTersimpan {
    pub id: String,
    pub santri_id: String,
    pub status: StatusTersimpan,
    pub kedaluwarsa_at: SystemTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pembatalan {
    pub izin_id: String,
    pub oleh: Option<String>,
    pub waktu: SystemTime,
}

/// Satu baris daftar izin (IZN-03).
#[derive(Clone, PartialEq, Eq)]
pub struct BarisIzin {
    pub id: String,
    pub santri_id: String,
    pub nomor_santri: Option<String>,
    pub nama_santri: String,
    pub nama_kabkota: String,
    pub diterbitkan_at: SystemTime,
    pub kedaluwarsa_at: SystemTime,
    pub status: StatusIzin,
    pub penerbit: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterIzin {
    pub status: Option<StatusIzin>,
    pub halaman: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HalamanIzin {
    pub izin: Vec<BarisIzin>,
    pub ada_berikutnya: bool,
}

/// Isi tidak ditampilkan di Debug: berisi nama santri (PRIV-01).
impl std::fmt::Debug for SantriIzin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SantriIzin(..)")
    }
}

impl std::fmt::Debug for BarisIzin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BarisIzin(..)")
    }
}

/// Siapa yang membaca dan kapan: cakupan wilayah pengguna (D-55) dan waktu status izin dihitung.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pembaca<'a> {
    pub cakupan: &'a CakupanWilayah,
    pub sekarang: SystemTime,
}

/// Port penyimpanan izin. Santri dibaca dengan cakupan wajib lewat domisili terkininya; izin
/// dibaca lewat kab/kota DPD tempat izin itu dicatat (D-55).
pub trait RepositoriIzin {
    /// Santri itu dengan izin aktifnya pada waktu baca. Adaptor database mengunci baris santri
    /// sampai transaksi selesai, agar dua penerbitan bersamaan berjalan berurutan.
    fn santri(
        &self,
        santri_id: &str,
        pembaca: &Pembaca<'_>,
    ) -> impl Future<Output = Result<Option<SantriIzin>, GalatPenyimpanan>> + Send;

    /// Mengembalikan ID izin baru.
    fn simpan(
        &self,
        izin: &IzinBaru,
    ) -> impl Future<Output = Result<String, GalatPenyimpanan>> + Send;

    fn temukan(
        &self,
        izin_id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<IzinTersimpan>, GalatPenyimpanan>> + Send;

    fn batalkan(
        &self,
        pembatalan: &Pembatalan,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Terbaru lebih dulu; status dihitung pada waktu baca.
    fn daftar(
        &self,
        filter: &FilterIzin,
        pembaca: &Pembaca<'_>,
    ) -> impl Future<Output = Result<HalamanIzin, GalatPenyimpanan>> + Send;
}

/// Jumlah izin aktif untuk beranda (D-68), dalam cakupan lewat kab/kota DPD tempat izin dicatat.
pub trait RepositoriBerandaIzin {
    /// Izin berstatus aktif yang belum kedaluwarsa pada waktu baca, untuk santri yang belum
    /// dihapus.
    fn jumlah_aktif(
        &self,
        pembaca: &Pembaca<'_>,
    ) -> impl Future<Output = Result<u64, GalatPenyimpanan>> + Send;
}

/// Port kedatangan santri. Sampai tabel kedatangan dibuat (Langkah 5), adaptornya menjawab tidak
/// di pondok dan belum pernah keluar.
pub trait PortKedatangan {
    fn keadaan(
        &self,
        santri_id: &str,
    ) -> impl Future<Output = Result<KeadaanKedatangan, GalatPenyimpanan>> + Send;
}
