//! Tinjauan aksi perangkat yang ditolak (OFF-02, D-83): Admin menandai aksi sudah ditinjau dengan
//! catatan wajib.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::CakupanWilayah;

use super::Penolakan;

pub const CATATAN_TINJAU_MAKS: usize = 500;

/// Aksi per halaman daftar aksi pos.
pub const UKURAN_HALAMAN_AKSI_POS: u32 = 50;

/// Tab daftar: `ditolak` menunggu tinjauan, `ditinjau` sudah diberi catatan Admin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTinjauan {
    PerluDitinjau,
    SudahDitinjau,
}

impl StatusTinjauan {
    pub fn kode(self) -> &'static str {
        match self {
            Self::PerluDitinjau => "ditolak",
            Self::SudahDitinjau => "ditinjau",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterAksiPos {
    pub status: StatusTinjauan,
    pub halaman: u32,
}

/// Santri yang dituju aksi, seperlunya untuk tautan ke profilnya.
#[derive(Clone, PartialEq, Eq)]
pub struct SantriAksi {
    pub id: String,
    pub nomor: Option<String>,
    pub nama: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Tinjauan {
    pub oleh: Option<String>,
    pub waktu: SystemTime,
    pub catatan: String,
}

/// Satu aksi pos yang ditolak, tanpa isi mentahnya (PRIV-01). `admin_pos` dan `oleh` adalah
/// username; `santri` kosong bila aksinya tidak menunjuk santri.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AksiDitolak {
    pub id: String,
    pub jenis: String,
    pub terjadi_at: SystemTime,
    pub perangkat: String,
    pub admin_pos: Option<String>,
    pub penolakan: Penolakan,
    pub santri: Option<SantriAksi>,
    pub tinjauan: Option<Tinjauan>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HalamanAksiPos {
    pub aksi: Vec<AksiDitolak>,
    pub ada_berikutnya: bool,
}

/// Aksi yang ditandai sudah ditinjau.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TandaTinjau {
    pub aksi_id: String,
    pub oleh: Option<String>,
    pub waktu: SystemTime,
    pub catatan: CatatanTinjau,
}

/// Isi tidak ditampilkan di Debug: berisi nama santri (PRIV-01).
impl std::fmt::Debug for SantriAksi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SantriAksi(..)")
    }
}

/// Catatan diketik bebas dan bisa menyebut nama, jadi tidak ditampilkan di Debug (PRIV-01).
impl std::fmt::Debug for Tinjauan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tinjauan(..)")
    }
}

impl std::fmt::Debug for CatatanTinjau {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CatatanTinjau(..)")
    }
}

/// Port aksi yang ditolak. DPD hanya membaca aksi yang santrinya berdomisili di kab/kotanya;
/// aksi tanpa santri hanya untuk Admin (D-83).
pub trait RepositoriTinjauan {
    /// Terbaru lebih dulu menurut waktu kejadian.
    fn daftar(
        &self,
        filter: &FilterAksiPos,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<HalamanAksiPos, GalatPenyimpanan>> + Send;

    fn jumlah_perlu_ditinjau(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<u64, GalatPenyimpanan>> + Send;

    /// Aksi yang ditolak atau sudah ditinjau; aksi yang diterima tidak ditemukan.
    fn temukan(
        &self,
        aksi_id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<AksiDitolak>, GalatPenyimpanan>> + Send;

    fn tandai(
        &self,
        tanda: &TandaTinjau,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Catatan Admin saat menandai aksi sudah ditinjau: tidak kosong, paling panjang 500 karakter.
#[derive(Clone, PartialEq, Eq)]
pub struct CatatanTinjau(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CatatanTidakSah {
    #[error("catatan tinjauan kosong")]
    Kosong,
    #[error("catatan tinjauan terlalu panjang")]
    TerlaluPanjang,
}

impl KodeKesalahan for CatatanTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::Kosong => "catatan_tinjau_kosong",
            Self::TerlaluPanjang => "catatan_tinjau_terlalu_panjang",
        }
    }
}

impl CatatanTinjau {
    pub fn baru(teks: &str) -> Result<Self, CatatanTidakSah> {
        let teks = teks.trim();
        if teks.is_empty() {
            return Err(CatatanTidakSah::Kosong);
        }
        if teks.chars().count() > CATATAN_TINJAU_MAKS {
            return Err(CatatanTidakSah::TerlaluPanjang);
        }
        Ok(Self(teks.to_owned()))
    }

    pub fn teks(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "tinjauan_tests.rs"]
mod tests;
