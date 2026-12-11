//! Jumlah kedatangan sebelumnya (SAN-06) dan status kedatangan yang dihitung darinya (D-05,
//! KED-03). Sampai tabel kedatangan ada (Langkah 5), status hanya memakai jumlah sebelumnya; aturan
//! status lalu pindah ke `crates/aturan` agar sama di server dan pos (D-63).

use crate::bersama::Tanggal;

/// Kedatangan bernomor sampai ke-10; mulai ke-11 "Sering" (D-05).
const KEDATANGAN_BERNOMOR_TERAKHIR: u32 = 10;

/// Kedatangan wajar per tahun sejak tanggal masuk pertama (OP-09).
const KEDATANGAN_WAJAR_PER_TAHUN: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKedatangan {
    BelumPernah,
    /// Kedatangan ke-1 sampai ke-10.
    Ke(u8),
    Sering,
}

impl StatusKedatangan {
    pub fn dari_jumlah(jumlah: u32) -> Self {
        match u8::try_from(jumlah) {
            Ok(0) => Self::BelumPernah,
            Ok(urutan) if jumlah <= KEDATANGAN_BERNOMOR_TERAKHIR => Self::Ke(urutan),
            _ => Self::Sering,
        }
    }
}

/// Status dari jumlah kedatangan sebelumnya; "belum diisi" dihitung 0 (KED-03).
pub fn status_dari_sebelumnya(sebelumnya: Option<u32>) -> StatusKedatangan {
    StatusKedatangan::dari_jumlah(sebelumnya.unwrap_or(0))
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
