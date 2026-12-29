//! Kunci santri yang data pribadinya dihapus (D-103): impor ulang file lama tidak boleh membuat
//! santri itu lagi. Yang disimpan hanya sidik satu arah dari kunci pencocokan impor (D-71),
//! tanpa ID santri, jadi tidak bisa dibalik atau ditautkan ke riwayatnya.

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::santri::domain::KunciSantriLama;

/// Teks yang disidik: kunci yang sama dengan pencarian santri lama oleh impor (D-71, IMP-07),
/// sehingga baris impor ulang yang dinormalkan sama menghasilkan teks yang sama.
pub fn isi_sidik(kunci: &KunciSantriLama) -> String {
    let nomor = kunci.nomor_lama.as_deref().unwrap_or_default();
    let lahir = kunci.tanggal_lahir.map(iso).unwrap_or_default();
    format!("santri_lama|{nomor}|{}|{lahir}", kunci.nama)
}

fn iso(tanggal: Tanggal) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        tanggal.tahun(),
        tanggal.bulan(),
        tanggal.hari()
    )
}

pub trait RepositoriKunciDihapus {
    fn simpan(
        &self,
        kunci: &KunciSantriLama,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Apakah kunci ini milik santri yang datanya sudah dihapus.
    fn is_dihapus(
        &self,
        kunci: &KunciSantriLama,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "sidik_dihapus_tests.rs"]
mod tests;
