//! Keputusan pencocokan teks kab/kota data lama (IMP-03, D-69): satu keputusan per kunci teks,
//! berlaku untuk semua baris impor dengan kunci yang sama.

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::wilayah::domain::KodeWilayah;

/// Kab/kota hasil pencocokan, dengan nama untuk ditampilkan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KabkotaTerpilih {
    pub kode: KodeWilayah,
    pub nama: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pencocokan {
    pub id: String,
    /// Kunci teks (huruf besar, spasi dirapikan); bukan data pribadi.
    pub teks: String,
    /// Kosong = masih di antrean manual.
    pub kabkota: Option<KabkotaTerpilih>,
    pub is_otomatis: bool,
    /// Baris impor terbaca yang memakai teks ini.
    pub jumlah_baris: u32,
}

/// Admin memilih kab/kota untuk satu teks; menggantikan keputusan sebelumnya.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeputusanAdmin {
    pub id: String,
    pub kode: KodeWilayah,
    pub oleh: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalPencocokan {
    #[error("pencocokan kab/kota tidak ditemukan")]
    TidakDitemukan,
    #[error("kode bukan kab/kota yang dikenal")]
    KabkotaTidakDikenal,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalPencocokan {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "pencocokan_tidak_ditemukan",
            Self::KabkotaTidakDikenal => "kabkota_tidak_dikenal",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Port tabel keputusan pencocokan.
pub trait RepositoriPencocokan {
    /// Kunci kab/kota baris terbaca batch itu yang belum punya keputusan, tanpa duplikat.
    fn kunci_tanpa_keputusan(
        &self,
        batch_id: &str,
    ) -> impl Future<Output = Result<Vec<String>, GalatPenyimpanan>> + Send;

    /// Keputusan otomatis; `None` = masuk antrean manual. Kunci yang sudah punya keputusan
    /// tidak diubah.
    fn simpan_otomatis(
        &self,
        kunci: &str,
        kode: Option<&KodeWilayah>,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Antrean (belum cocok) lebih dulu, lalu urut teks.
    fn daftar(&self) -> impl Future<Output = Result<Vec<Pencocokan>, GalatPenyimpanan>> + Send;

    fn temukan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<Pencocokan>, GalatPenyimpanan>> + Send;

    fn putuskan(
        &self,
        keputusan: &KeputusanAdmin,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}
