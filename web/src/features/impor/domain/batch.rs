//! Batch impor: satu file unggahan beserta kemajuan pembacaannya (IMP-01, D-64).

use std::time::SystemTime;

use crate::bersama::KodeKesalahan;

use super::{AlasanGagal, BarisLama};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusBatch {
    Diproses,
    PerluTinjau,
    Selesai,
    /// File tidak terbaca; tidak ada baris yang diproses.
    Gagal,
}

impl StatusBatch {
    pub const SEMUA: [Self; 4] = [
        Self::Diproses,
        Self::PerluTinjau,
        Self::Selesai,
        Self::Gagal,
    ];

    pub fn kode(self) -> &'static str {
        match self {
            Self::Diproses => "diproses",
            Self::PerluTinjau => "perlu_tinjau",
            Self::Selesai => "selesai",
            Self::Gagal => "gagal",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|status| status.kode() == kode)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LembarTidakTerbaca {
    #[error("file bukan lembar kerja .xls atau .xlsx yang bisa dibaca")]
    BukanLembarKerja,
    #[error("file tidak berisi lembar kerja")]
    TanpaLembar,
}

impl KodeKesalahan for LembarTidakTerbaca {
    fn kode(&self) -> &'static str {
        match self {
            Self::BukanLembarKerja => "file_tidak_terbaca",
            Self::TanpaLembar => "file_tanpa_lembar",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchBaru {
    pub nama_file: String,
    pub file_path: String,
    pub oleh: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchImpor {
    pub id: String,
    pub status: StatusBatch,
    /// Kosong setelah file dibaca dan dihapus.
    pub file_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HasilBaris {
    Terbaca(Box<BarisLama>),
    Gagal(AlasanGagal),
}

/// Satu baris file beserta nomornya (mulai 1, seperti di aplikasi lembar kerja).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisTerbaca {
    pub nomor_baris: u32,
    pub hasil: HasilBaris,
}

/// Kemajuan dan hasil satu batch untuk halaman impor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanBatch {
    pub id: String,
    pub nama_file: String,
    pub status: StatusBatch,
    /// File masih menunggu atau sedang dibaca job antrean.
    pub sedang_dibaca: bool,
    pub dibuat: SystemTime,
    /// Kosong selama file belum mulai dibaca.
    pub jumlah_baris: Option<u32>,
    pub baris_dibaca: u32,
    pub terbaca: u32,
    pub gagal: u32,
    pub alasan_gagal: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisGagal {
    pub nomor_baris: u32,
    pub alasan: String,
}
