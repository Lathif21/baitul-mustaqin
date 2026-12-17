//! Peringatan 6 minggu di beranda Admin (KED-05, D-02, D-86): dihitung per tanggal WIB, sama
//! seperti jeda, sehingga jam masuk tidak menggeser hari H.

use std::time::SystemTime;

use crate::bersama::Tanggal;

/// Lama tinggal paling panjang (D-02): 6 minggu.
pub const ENAM_MINGGU_HARI: i64 = 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeringatanEnamMinggu {
    /// Tanggal 6 minggu jatuh besok (H-1).
    Besok,
    /// Hari ini tanggal 6 minggu (`lewat_hari` 0) atau sudah terlewat.
    SudahEnamMinggu { lewat_hari: u64 },
}

impl PeringatanEnamMinggu {
    pub fn kode(self) -> &'static str {
        match self {
            Self::Besok => "besok",
            Self::SudahEnamMinggu { .. } => "sudah",
        }
    }

    pub fn lewat_hari(self) -> u64 {
        match self {
            Self::Besok => 0,
            Self::SudahEnamMinggu { lewat_hari } => lewat_hari,
        }
    }
}

/// Tanggal 6 minggu = tanggal masuk WIB + 42 hari. `None` bila belum H-1.
pub fn peringatan_enam_minggu(
    waktu_masuk: SystemTime,
    sekarang: SystemTime,
) -> Option<PeringatanEnamMinggu> {
    let tinggal = Tanggal::wib_pada(waktu_masuk).hari_sampai(Tanggal::wib_pada(sekarang));
    match tinggal - ENAM_MINGGU_HARI {
        -1 => Some(PeringatanEnamMinggu::Besok),
        lewat if lewat >= 0 => Some(PeringatanEnamMinggu::SudahEnamMinggu {
            lewat_hari: lewat.unsigned_abs(),
        }),
        _ => None,
    }
}

/// Santri yang sedang di pondok, cukup untuk satu baris peringatan di beranda.
#[derive(Clone, PartialEq, Eq)]
pub struct KedatanganDiPondok {
    pub santri_id: String,
    pub nomor_santri: Option<String>,
    pub nama: String,
    pub nomor_kamar: String,
    pub waktu_masuk: SystemTime,
}

/// Isi tidak ditampilkan di Debug: berisi nama (PRIV-01).
impl std::fmt::Debug for KedatanganDiPondok {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KedatanganDiPondok(..)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KedatanganEnamMinggu {
    pub kedatangan: KedatanganDiPondok,
    pub peringatan: PeringatanEnamMinggu,
}

#[cfg(test)]
#[path = "enam_minggu_tests.rs"]
mod tests;
