//! Domain santri: pendaftaran (SAN-01), nomor santri (SAN-02), dan foto (FOTO-02).

mod foto;
mod jenis_kelamin;
mod kontak;
mod nomor_santri;
mod pendaftaran;
mod periksa_isian;

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::KodeWilayah;

pub use foto::{
    FotoTidakSah, TINGGI_FOTO_MAKS, TINGGI_FOTO_MIN, UkuranGambar, periksa_foto, ukuran_gambar,
};
pub use jenis_kelamin::JenisKelamin;
pub use kontak::{Email, EmailTidakValid, NoHp, NoHpTidakValid};
pub use nomor_santri::{GagalSusunNomor, NomorSantri, NomorSantriTidakValid, URUTAN_TERAKHIR};
pub use pendaftaran::{
    AlamatRapi, BidangSantri, DataSantriBaru, DomisiliBaru, GalatBidang, IsianDomisili, IsianSah,
    Kontak, Persetujuan, SantriBaru,
};
pub use periksa_isian::periksa_isian;

#[derive(Debug, thiserror::Error)]
pub enum GagalAmbilUrutan {
    #[error("urutan nomor santri untuk tanggal dan DPD ini sudah habis")]
    Habis,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Penghitung `NNN` per tanggal per DPD (SAN-02). Adaptor database mengambil urutan di dalam
/// transaksi pendaftaran: dua pendaftaran bersamaan tidak pernah mendapat urutan yang sama, dan
/// pendaftaran yang dibatalkan tidak meninggalkan celah.
pub trait RepositoriUrutanNomor {
    fn ambil_berikutnya(
        &self,
        tanggal: &Tanggal,
        kode_dpd: &KodeWilayah,
    ) -> impl Future<Output = Result<u16, GagalAmbilUrutan>> + Send;
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanSantri {
    /// Dua pendaftaran bersamaan dengan NIK yang sama: indeks unik menolak yang kedua (NIK-02).
    #[error("NIK sudah dipakai santri lain")]
    NikSudahDipakai,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Port penyimpanan santri. Query baca menerima cakupan wilayah sebagai parameter wajib (D-55).
pub trait RepositoriSantri {
    /// Menyimpan santri beserta domisili pertamanya; mengembalikan ID santri.
    fn simpan(
        &self,
        santri: &SantriBaru,
    ) -> impl Future<Output = Result<String, GagalSimpanSantri>> + Send;

    /// Path foto santri itu bila ada dan termasuk cakupan (PRIV-04).
    fn path_foto(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<String>, GalatPenyimpanan>> + Send;
}

/// Port penyimpan file foto di disk privat (PRIV-04).
pub trait PenyimpanFoto {
    /// Mengembalikan path file yang tersimpan.
    fn simpan(&self, isi: &[u8]) -> impl Future<Output = Result<String, GalatPenyimpanan>> + Send;

    fn hapus(&self, path: &str) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}
