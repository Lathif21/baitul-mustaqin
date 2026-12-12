//! Jeda minimal 1 bulan setelah scan keluar (D-03, OP-02). Aturan ini tinggal di fitur izin sampai
//! crate `crates/aturan/` dibuat di Langkah 5, lalu pindah ke sana agar dipakai juga oleh pos.

use crate::bersama::Tanggal;

/// Tanggal yang sama bulan berikutnya; bila tidak ada, akhir bulan itu (31 Jan → 28/29 Feb).
pub fn tanggal_boleh_masuk(keluar: Tanggal) -> Tanggal {
    let (tahun, bulan) = match keluar.bulan() {
        12 => (keluar.tahun() + 1, 1),
        bulan => (keluar.tahun(), bulan + 1),
    };
    (1..=keluar.hari())
        .rev()
        .find_map(|hari| Tanggal::dari(tahun, bulan, hari).ok())
        .unwrap_or(keluar)
}

/// Tanggal paling awal boleh masuk bila jeda belum terpenuhi hari ini (IZN-01, D-20); izin tetap
/// boleh terbit, DPD hanya diperingatkan.
pub fn peringatan_jeda(keluar_terakhir: Option<Tanggal>, hari_ini: Tanggal) -> Option<Tanggal> {
    keluar_terakhir
        .map(tanggal_boleh_masuk)
        .filter(|boleh| *boleh > hari_ini)
}

#[cfg(test)]
#[path = "jeda_tests.rs"]
mod tests;
