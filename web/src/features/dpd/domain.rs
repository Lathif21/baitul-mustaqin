use std::future::Future;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dpd {
    /// UUIDv7 dalam bentuk teks.
    pub id: String,
    pub kode_kabkota: KodeWilayah,
    pub nama: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanDpd {
    #[error("DPD untuk kab/kota ini sudah ada")]
    SudahAda,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Port penyimpanan DPD.
pub trait RepositoriDpd {
    /// `id` adalah UUID DPD dalam bentuk teks.
    fn temukan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<Dpd>, GalatPenyimpanan>> + Send;

    fn temukan_untuk(
        &self,
        kode_kabkota: &KodeWilayah,
    ) -> impl Future<Output = Result<Option<Dpd>, GalatPenyimpanan>> + Send;

    /// Menolak DPD kedua untuk kab/kota yang sama walau pengecekan `temukan_untuk` terlewati.
    fn buat(
        &self,
        kode_kabkota: &KodeWilayah,
        nama: &str,
    ) -> impl Future<Output = Result<Dpd, GagalSimpanDpd>> + Send;
}
