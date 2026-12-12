//! Peringatan jeda saat izin terbit (IZN-01, D-20). Aturan jedanya sendiri (D-03, OP-02) ada di
//! crate `aturan`, sama dengan yang dipakai pos saat scan masuk.

use std::time::SystemTime;

use aturan::jeda::periksa_jeda;

use crate::bersama::{Tanggal, waktu_aturan};

/// Tanggal paling awal boleh masuk bila jeda belum terpenuhi sekarang; izin tetap boleh terbit,
/// DPD hanya diperingatkan.
pub fn peringatan_jeda(
    keluar_terakhir: Option<SystemTime>,
    sekarang: SystemTime,
) -> Option<Tanggal> {
    let belum = periksa_jeda(keluar_terakhir.map(waktu_aturan), waktu_aturan(sekarang)).err()?;
    Some(Tanggal::from(belum.boleh_masuk))
}

#[cfg(test)]
#[path = "jeda_tests.rs"]
mod tests;
