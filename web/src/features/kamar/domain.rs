//! Kamar dipilih saat scan masuk sesuai jenis kelamin santri (D-09). Kamar tidak dihapus, hanya
//! dinonaktifkan, agar riwayat penghuni tetap utuh (D-77).

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::santri::domain::JenisKelamin;

/// Isian kamar dari Admin; nomor sudah dirapikan (tanpa spasi di ujung) oleh pemanggil.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataKamar {
    pub nomor: String,
    pub jenis_kelamin: JenisKelamin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanKamar {
    pub id: String,
    pub nomor: String,
    pub jenis_kelamin: JenisKelamin,
    pub is_aktif: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanKamar {
    /// Nomor sama tanpa membedakan huruf besar/kecil.
    #[error("nomor kamar sudah dipakai")]
    NomorSudahAda,
    #[error("kamar tidak ditemukan")]
    TidakDitemukan,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalSimpanKamar {
    fn kode(&self) -> &'static str {
        match self {
            Self::NomorSudahAda => "nomor_kamar_sudah_ada",
            Self::TidakDitemukan => "kamar_tidak_ditemukan",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

pub trait RepositoriKamar {
    fn daftar(&self) -> impl Future<Output = Result<Vec<RingkasanKamar>, GalatPenyimpanan>> + Send;

    fn temukan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<RingkasanKamar>, GalatPenyimpanan>> + Send;

    /// ID kamar baru.
    fn buat(
        &self,
        data: &DataKamar,
    ) -> impl Future<Output = Result<String, GagalSimpanKamar>> + Send;

    fn ubah(
        &self,
        id: &str,
        data: &DataKamar,
    ) -> impl Future<Output = Result<(), GagalSimpanKamar>> + Send;

    fn nonaktifkan(&self, id: &str) -> impl Future<Output = Result<(), GagalSimpanKamar>> + Send;

    fn aktifkan(&self, id: &str) -> impl Future<Output = Result<(), GagalSimpanKamar>> + Send;
}
