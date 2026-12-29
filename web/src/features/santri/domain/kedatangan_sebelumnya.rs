//! Jumlah kedatangan sebelumnya (SAN-06) dan batas wajarnya (OP-09). Status kedatangan dihitung
//! bersama kedatangan di sistem oleh fitur kedatangan (KED-03, D-82).

use crate::bersama::Tanggal;

/// Kedatangan wajar per tahun sejak tanggal masuk pertama (OP-09).
const KEDATANGAN_WAJAR_PER_TAHUN: u32 = 10;

/// Jumlah kedatangan sebelumnya yang masih wajar (OP-09): 10 × tahun sejak tanggal masuk
/// pertama, tahun berjalan ikut dihitung. Tanpa tanggal masuk pertama tidak ada batas.
pub fn batas_wajar(masuk_pertama: Option<Tanggal>, hari_ini: Tanggal) -> Option<u32> {
    let masuk = masuk_pertama?;
    let tahun_penuh = tahun_penuh_antara(masuk, hari_ini).max(0);
    let tahun = u32::try_from(tahun_penuh).unwrap_or(0) + 1;
    Some(tahun.saturating_mul(KEDATANGAN_WAJAR_PER_TAHUN))
}

fn tahun_penuh_antara(awal: Tanggal, akhir: Tanggal) -> i32 {
    let belum_genap = (akhir.bulan(), akhir.hari()) < (awal.bulan(), awal.hari());
    akhir.tahun() - awal.tahun() - i32::from(belum_genap)
}

#[cfg(test)]
#[path = "kedatangan_sebelumnya_tests.rs"]
mod tests;
