//! Jumlah kedatangan sebelumnya (SAN-06) dan status kedatangan yang dihitung darinya (D-05,
//! KED-03). Aturan status ada di crate `aturan`, sama dengan pos; sampai tabel kedatangan ada,
//! profil hanya memakai jumlah sebelumnya (D-63, D-75).

pub use aturan::kedatangan::StatusKedatangan;
use aturan::kedatangan::urutan_kedatangan;

use crate::bersama::Tanggal;

/// Kedatangan wajar per tahun sejak tanggal masuk pertama (OP-09).
const KEDATANGAN_WAJAR_PER_TAHUN: u32 = 10;

/// Status dari jumlah kedatangan sebelumnya saja, sebelum ada kedatangan di sistem (KED-03).
pub fn status_dari_sebelumnya(sebelumnya: Option<u32>) -> StatusKedatangan {
    StatusKedatangan::dari_urutan(urutan_kedatangan(sebelumnya, 0))
}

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
