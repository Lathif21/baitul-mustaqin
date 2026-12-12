//! Status izin (IZN-02, D-19): aktif sampai dipakai satu scan masuk atau sampai 30 hari setelah
//! terbit. Kedaluwarsa dihitung dari waktu, tidak disimpan.

use std::time::{Duration, SystemTime};

/// Masa berlaku izin yang belum dipakai (D-19).
pub const MASA_BERLAKU: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub fn kedaluwarsa_untuk(diterbitkan: SystemTime) -> SystemTime {
    diterbitkan + MASA_BERLAKU
}

/// Status yang disimpan di database.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTersimpan {
    Aktif,
    Dipakai,
    Dibatalkan,
}

impl StatusTersimpan {
    pub fn kode(self) -> &'static str {
        match self {
            Self::Aktif => "aktif",
            Self::Dipakai => "dipakai",
            Self::Dibatalkan => "dibatalkan",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        [Self::Aktif, Self::Dipakai, Self::Dibatalkan]
            .into_iter()
            .find(|status| status.kode() == kode)
    }
}

/// Status yang ditampilkan (IZN-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusIzin {
    Aktif,
    Dipakai,
    Kedaluwarsa,
    Dibatalkan,
}

impl StatusIzin {
    pub const SEMUA: [Self; 4] = [
        Self::Aktif,
        Self::Dipakai,
        Self::Kedaluwarsa,
        Self::Dibatalkan,
    ];

    /// Izin aktif yang sudah melewati `kedaluwarsa_at` menjadi kedaluwarsa.
    pub fn pada(
        tersimpan: StatusTersimpan,
        kedaluwarsa_at: SystemTime,
        sekarang: SystemTime,
    ) -> Self {
        match tersimpan {
            StatusTersimpan::Aktif if sekarang >= kedaluwarsa_at => Self::Kedaluwarsa,
            StatusTersimpan::Aktif => Self::Aktif,
            StatusTersimpan::Dipakai => Self::Dipakai,
            StatusTersimpan::Dibatalkan => Self::Dibatalkan,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Aktif => "aktif",
            Self::Dipakai => "dipakai",
            Self::Kedaluwarsa => "kedaluwarsa",
            Self::Dibatalkan => "dibatalkan",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|status| status.kode() == kode)
    }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
