//! Kejadian penitipan (TTP-04, D-31, D-85): Admin mencatat barang titipan yang hilang, rusak, atau
//! tidak sesuai, dengan keterangan wajib, untuk penitipan aktif maupun yang sudah diambil.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

pub const KETERANGAN_KEJADIAN_MAKS: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisKejadian {
    Hilang,
    Rusak,
    TidakSesuai,
}

impl JenisKejadian {
    pub const SEMUA: [Self; 3] = [Self::Hilang, Self::Rusak, Self::TidakSesuai];

    pub fn kode(self) -> &'static str {
        match self {
            Self::Hilang => "hilang",
            Self::Rusak => "rusak",
            Self::TidakSesuai => "tidak_sesuai",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|jenis| jenis.kode() == kode)
    }
}

/// Keterangan kejadian: tidak kosong setelah spasi di tepi dibuang, paling panjang 500 karakter.
#[derive(Clone, PartialEq, Eq)]
pub struct KeteranganKejadian(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum KeteranganTidakSah {
    #[error("keterangan kejadian kosong")]
    Kosong,
    #[error("keterangan kejadian terlalu panjang")]
    TerlaluPanjang,
}

impl KodeKesalahan for KeteranganTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::Kosong => "keterangan_kejadian_kosong",
            Self::TerlaluPanjang => "keterangan_kejadian_terlalu_panjang",
        }
    }
}

impl KeteranganKejadian {
    pub fn baru(teks: &str) -> Result<Self, KeteranganTidakSah> {
        let teks = teks.trim();
        if teks.is_empty() {
            return Err(KeteranganTidakSah::Kosong);
        }
        if teks.chars().count() > KETERANGAN_KEJADIAN_MAKS {
            return Err(KeteranganTidakSah::TerlaluPanjang);
        }
        Ok(Self(teks.to_owned()))
    }

    pub fn teks(&self) -> &str {
        &self.0
    }
}

/// Keterangan diketik bebas dan bisa menyebut nama (PRIV-01).
impl std::fmt::Debug for KeteranganKejadian {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KeteranganKejadian(..)")
    }
}

/// Penitipan yang kejadiannya dicatat, dengan santri untuk judul halaman.
#[derive(Clone, PartialEq, Eq)]
pub struct PenitipanUntukKejadian {
    pub id: String,
    pub santri_id: String,
    pub nama_santri: String,
    pub nomor_santri: Option<String>,
    pub kode_loker: String,
    pub dititipkan_at: SystemTime,
    pub diambil_at: Option<SystemTime>,
}

/// Nama santri tidak ditampilkan di Debug (PRIV-01).
impl std::fmt::Debug for PenitipanUntukKejadian {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PenitipanUntukKejadian")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KejadianBaru {
    pub penitipan_id: String,
    pub jenis: JenisKejadian,
    pub keterangan: KeteranganKejadian,
    pub oleh: String,
    pub waktu: SystemTime,
}

#[derive(Clone, PartialEq, Eq)]
pub struct KejadianTercatat {
    pub jenis: JenisKejadian,
    pub keterangan: String,
    pub oleh: Option<String>,
    pub waktu: SystemTime,
}

impl std::fmt::Debug for KejadianTercatat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KejadianTercatat")
            .field("jenis", &self.jenis)
            .finish_non_exhaustive()
    }
}

/// Kejadian penitipan; hanya Admin yang memakainya, jadi tanpa cakupan.
pub trait RepositoriKejadianPenitipan {
    /// Penitipan milik santri yang belum dihapus.
    fn temukan(
        &self,
        penitipan_id: &str,
    ) -> impl Future<Output = Result<Option<PenitipanUntukKejadian>, GalatPenyimpanan>> + Send;

    /// Kejadian penitipan itu, terbaru lebih dulu.
    fn kejadian(
        &self,
        penitipan_id: &str,
    ) -> impl Future<Output = Result<Vec<KejadianTercatat>, GalatPenyimpanan>> + Send;

    /// Menyimpan kejadian dengan ID baru.
    fn simpan(
        &self,
        kejadian: &KejadianBaru,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "kejadian_tests.rs"]
mod tests;
