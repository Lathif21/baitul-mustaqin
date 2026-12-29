//! Pembaruan aplikasi pos dari server sendiri (OP-15, D-98): versi rilis, pilihan pembaruan untuk
//! perangkat, dan port gudang rilis. Installer dan tanda tangannya dibuat di luar server.

use std::fmt;
use std::future::Future;

use crate::bersama::GalatPenyimpanan;

/// Versi aplikasi pos `MAYOR.MINOR.PATCH` tanpa pra-rilis. Teks yang sah hanya angka, sehingga
/// versi aman dipakai sebagai nama folder rilis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VersiPos {
    mayor: u32,
    minor: u32,
    patch: u32,
}

impl VersiPos {
    pub fn dari_teks(teks: &str) -> Option<Self> {
        let mut bagian = teks.split('.').map(angka_versi);
        let versi = Self {
            mayor: bagian.next()??,
            minor: bagian.next()??,
            patch: bagian.next()??,
        };
        bagian.next().is_none().then_some(versi)
    }
}

/// Satu angka versi: hanya digit, tanpa nol di depan agar teks dan folder rilis selalu sama.
fn angka_versi(teks: &str) -> Option<u32> {
    let is_digit = !teks.is_empty() && teks.bytes().all(|huruf| huruf.is_ascii_digit());
    let is_nol_di_depan = teks.len() > 1 && teks.starts_with('0');
    (is_digit && !is_nol_di_depan).then(|| teks.parse().ok())?
}

impl fmt::Display for VersiPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.mayor, self.minor, self.patch)
    }
}

/// Versi tertinggi yang lebih baru dari versi terpasang, bila ada.
pub fn versi_pembaruan(tersedia: &[VersiPos], terpasang: VersiPos) -> Option<VersiPos> {
    tersedia
        .iter()
        .copied()
        .filter(|versi| *versi > terpasang)
        .max()
}

/// Komputer pos hanya Windows 10/11 64-bit (OP-14).
pub fn is_platform_didukung(target: &str, arch: &str) -> bool {
    target == "windows" && arch == "x86_64"
}

/// Satu rilis: installer ditandatangani dengan kunci updater milik pengurus (D-98).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RilisPos {
    pub versi: VersiPos,
    pub tanda_tangan: String,
    pub catatan: String,
}

pub trait GudangRilis {
    /// Versi yang installer dan tanda tangannya lengkap.
    fn versi_tersedia(
        &self,
    ) -> impl Future<Output = Result<Vec<VersiPos>, GalatPenyimpanan>> + Send;

    fn rilis(
        &self,
        versi: VersiPos,
    ) -> impl Future<Output = Result<RilisPos, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
