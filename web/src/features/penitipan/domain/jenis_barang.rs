//! Jenis barang yang dititipkan (TTP-01). Tidak dihapus karena dipakai riwayat penitipan; Admin
//! hanya menambah dan mengganti nama (D-77).

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanJenisBarang {
    pub id: String,
    pub nama: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanJenisBarang {
    /// Nama sama tanpa membedakan huruf besar/kecil.
    #[error("nama jenis barang sudah dipakai")]
    NamaSudahAda,
    #[error("jenis barang tidak ditemukan")]
    TidakDitemukan,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalSimpanJenisBarang {
    fn kode(&self) -> &'static str {
        match self {
            Self::NamaSudahAda => "nama_jenis_barang_sudah_ada",
            Self::TidakDitemukan => "jenis_barang_tidak_ditemukan",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

pub trait RepositoriJenisBarang {
    fn daftar(
        &self,
    ) -> impl Future<Output = Result<Vec<RingkasanJenisBarang>, GalatPenyimpanan>> + Send;

    fn temukan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<RingkasanJenisBarang>, GalatPenyimpanan>> + Send;

    /// ID jenis barang baru; nama sudah dirapikan oleh pemanggil.
    fn buat(
        &self,
        nama: &str,
    ) -> impl Future<Output = Result<String, GagalSimpanJenisBarang>> + Send;

    fn ganti_nama(
        &self,
        id: &str,
        nama: &str,
    ) -> impl Future<Output = Result<(), GagalSimpanJenisBarang>> + Send;
}
