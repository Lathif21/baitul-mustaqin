//! Scan masuk dan penitipan di pos (KED-01, TTP-01). Aturan urutan pengecekan ada di crate
//! `aturan` (OFF-05); modul ini menyiapkan keadaan lokal santri dan menyusun aksi `scan_masuk`
//! sesuai kontrak `fixtures/aksi/scan_masuk.json` (D-79).

mod keluar;
mod penitipan;
mod santri;

use std::future::Future;

use jiff::Timestamp;
use serde::Serialize;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

pub use keluar::{
    BarangLokal, CaraAmbil, IsianKeluar, KedatanganAktifLokal, KeluarSah, KonfirmasiPengambilan,
    PengambilanSah, PenitipanLokal, PenolakanKeluar, PenyimpananKeluar, RekamanScanKeluar,
    periksa_keluar, periksa_pengambilan,
};
pub use penitipan::{
    BarangDititipkan, PANJANG_KETERANGAN_MAKS, PermintaanPenitipan, kode_tanda_terima,
    periksa_penitipan,
};
pub use santri::{IzinLokal, KeadaanSantriLokal};

pub use aturan::loker::JenisKelamin;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Kamar {
    pub id: String,
    pub nomor: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LokerLokal {
    pub id: String,
    pub kode: String,
    pub penitipan_aktif: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct JenisBarang {
    pub id: String,
    pub nama: String,
}

/// Penolakan scan masuk di pos. Kode aturan bersama dan pengecekan aksi sama dengan server
/// (D-79); kode isian (`barang_kosong` dan seterusnya) hanya untuk layar pos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PenolakanMasuk {
    #[error("belum login")]
    BelumLogin,
    #[error("data santri belum tersinkron")]
    DataBelumTersinkron,
    #[error("{0}")]
    Aturan(aturan::scan_masuk::PenolakanScanMasuk),
    #[error("kamar tidak sesuai")]
    KamarTidakSesuai,
    #[error("loker tidak sesuai")]
    LokerTidakSesuai,
    #[error("jenis barang tidak ditemukan")]
    JenisBarangTidakDitemukan,
    #[error("penitipan tanpa barang")]
    BarangKosong,
    #[error("jumlah barang tidak sah")]
    JumlahTidakSah,
    #[error("keterangan terlalu panjang")]
    KeteranganTerlaluPanjang,
    #[error("nama jenis barang kosong")]
    NamaJenisBarangKosong,
}

impl PenolakanMasuk {
    pub fn kode(self) -> &'static str {
        match self {
            Self::BelumLogin => "belum_login",
            Self::DataBelumTersinkron => "data_belum_tersinkron",
            Self::Aturan(penolakan) => penolakan.kode(),
            Self::KamarTidakSesuai => "kamar_tidak_sesuai",
            Self::LokerTidakSesuai => "loker_tidak_sesuai",
            Self::JenisBarangTidakDitemukan => "jenis_barang_tidak_ditemukan",
            Self::BarangKosong => "barang_kosong",
            Self::JumlahTidakSah => "jumlah_tidak_sah",
            Self::KeteranganTerlaluPanjang => "keterangan_terlalu_panjang",
            Self::NamaJenisBarangKosong => "nama_jenis_barang_kosong",
        }
    }
}

/// Siapa dan kapan sebuah aksi dicatat di pos: Admin yang login (kosong bila belum login) dan
/// waktu kejadian di perangkat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KonteksPos {
    pub pengguna_id: Option<String>,
    pub waktu: Timestamp,
}

impl KonteksPos {
    pub fn pengguna(&self) -> Result<String, PenolakanMasuk> {
        self.pengguna_id.clone().ok_or(PenolakanMasuk::BelumLogin)
    }

    /// Waktu kejadian aksi, tanpa pecahan detik.
    pub fn terjadi_at(&self) -> Timestamp {
        Timestamp::from_second(self.waktu.as_second()).unwrap_or(self.waktu)
    }

    /// Waktu kedatangan dibulatkan ke awal menit, sama dengan server (D-79).
    pub fn awal_menit(&self) -> Timestamp {
        awal_menit(self.waktu)
    }
}

/// Waktu kedatangan dibulatkan ke awal menit, sama dengan server (D-79).
pub fn awal_menit(waktu: Timestamp) -> Timestamp {
    let detik = waktu.as_second();
    Timestamp::from_second(detik - detik.rem_euclid(60)).unwrap_or(waktu)
}

/// Satu scan masuk yang siap ditulis: tabel lokal dan antrean aksi dalam satu transaksi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekamanScanMasuk {
    pub aksi_id: String,
    pub pengguna_id: String,
    pub terjadi_at: Timestamp,
    /// Waktu kejadian dibulatkan ke awal menit, sama dengan server (D-79).
    pub waktu_masuk: Timestamp,
    pub kedatangan_id: String,
    pub santri_id: String,
    pub izin_id: String,
    pub kamar_id: String,
    pub penitipan: Option<RekamanPenitipan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekamanPenitipan {
    pub id: String,
    pub loker_id: String,
    /// Lengkap dengan awalan `TT-`.
    pub kode_tanda_terima: String,
    pub barang: Vec<(String, BarangDititipkan)>,
}

/// Jenis barang baru yang dibuat di pos beserta aksi `jenis_barang_baru` (D-78).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekamanJenisBarangBaru {
    pub aksi_id: String,
    pub pengguna_id: String,
    pub terjadi_at: Timestamp,
    pub jenis: JenisBarang,
}

pub trait PenyimpananKedatangan {
    fn keadaan_santri(
        &self,
        santri_id: &str,
    ) -> impl Future<Output = Result<Option<KeadaanSantriLokal>, GalatPenyimpanan>> + Send;

    /// Kamar aktif sejenis, urut nomor.
    fn kamar(
        &self,
        jenis_kelamin: JenisKelamin,
    ) -> impl Future<Output = Result<Vec<Kamar>, GalatPenyimpanan>> + Send;

    /// Loker sejenis beserta jumlah penitipan aktifnya, urut kode.
    fn loker(
        &self,
        jenis_kelamin: JenisKelamin,
    ) -> impl Future<Output = Result<Vec<LokerLokal>, GalatPenyimpanan>> + Send;

    /// Semua jenis barang, urut nama.
    fn jenis_barang(
        &self,
    ) -> impl Future<Output = Result<Vec<JenisBarang>, GalatPenyimpanan>> + Send;

    fn simpan_scan_masuk(
        &self,
        rekaman: &RekamanScanMasuk,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    fn simpan_jenis_barang_baru(
        &self,
        rekaman: &RekamanJenisBarangBaru,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// ID buatan perangkat (UUIDv7) dan kode tanda terima; dipalsukan di tes.
pub trait PembuatId {
    fn id_baru(&self) -> String;
    fn kode_tanda_terima(&self) -> String;
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
