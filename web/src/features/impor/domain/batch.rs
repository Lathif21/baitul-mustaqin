//! Batch impor: satu file unggahan beserta kemajuan pembacaannya (IMP-01, D-64).

use std::time::SystemTime;

use crate::bersama::KodeKesalahan;

use super::{AlasanGagal, BarisNormal};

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
    Terbaca(Box<BarisNormal>),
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
    /// Admin sudah menekan "Simpan ke data santri" dan job penyimpan belum selesai (D-70).
    pub sedang_disimpan: bool,
    pub dibuat: SystemTime,
    /// Kosong selama file belum mulai dibaca.
    pub jumlah_baris: Option<u32>,
    pub baris_dibaca: u32,
    pub hitungan: HitunganBaris,
    pub alasan_gagal: Option<String>,
}

/// Hitungan baris tersimpan satu batch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitunganBaris {
    /// Belum dibuatkan santri.
    pub terbaca: u32,
    /// Sudah dibuatkan santri tanpa catatan (IMP-04 s.d. IMP-06).
    pub baru: u32,
    /// Sudah dibuatkan santri dengan alasan perlu cek (D-70).
    pub perlu_cek: u32,
    /// Sama dengan santri dari impor sebelumnya; isian kosongnya dilengkapi (IMP-07).
    pub diperbarui: u32,
    pub gagal: u32,
    /// Baris terbaca yang tanggal lahirnya kosong, hanya tahun, atau tidak terbaca (IMP-02).
    pub tanggal_lahir_perlu_dilengkapi: u32,
    /// Baris yang teks kab/kotanya masih di antrean pencocokan manual (IMP-03).
    pub kabkota_belum_cocok: u32,
}

/// Baris yang dibuatkan santri tetapi perlu dicek Admin (D-70); alasan berupa kode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisPerluCek {
    pub nomor_baris: u32,
    pub alasan: Vec<String>,
    pub santri_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisGagal {
    pub nomor_baris: u32,
    pub alasan: String,
}
