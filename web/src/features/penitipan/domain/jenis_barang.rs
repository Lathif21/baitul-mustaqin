//! Jenis barang yang dititipkan (TTP-01). Tidak dihapus karena dipakai riwayat penitipan; Admin
//! hanya menambah dan mengganti nama (D-77).

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanJenisBarang {
    pub id: String,
    pub nama: String,
}

/// Jenis barang baru dari pos membawa ID buatan perangkat (TTP-01, D-78).
#[derive(Debug, thiserror::Error)]
pub enum GagalSatukanJenisBarang {
    #[error("nama jenis barang kosong")]
    NamaKosong,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalSatukanJenisBarang {
    fn kode(&self) -> &'static str {
        match self {
            Self::NamaKosong => "nama_jenis_barang_kosong",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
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

/// Jenis barang dari pos: ID buatan perangkat dipakai bila namanya baru; bila namanya sudah ada,
/// ID itu menjadi alias jenis yang sudah ada (D-78).
pub trait RepositoriJenisBarangPerangkat {
    /// ID di server untuk ID buatan perangkat: jenis itu sendiri atau tujuan aliasnya.
    fn id_server(
        &self,
        id_perangkat: &str,
    ) -> impl Future<Output = Result<Option<String>, GalatPenyimpanan>> + Send;

    /// Jenis bernama sama tanpa membedakan huruf besar/kecil.
    fn temukan_nama(
        &self,
        nama: &str,
    ) -> impl Future<Output = Result<Option<String>, GalatPenyimpanan>> + Send;

    fn buat_dengan_id(
        &self,
        jenis: &RingkasanJenisBarang,
    ) -> impl Future<Output = Result<(), GagalSimpanJenisBarang>> + Send;

    fn tambah_alias(
        &self,
        id_perangkat: &str,
        jenis_barang_id: &str,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}
