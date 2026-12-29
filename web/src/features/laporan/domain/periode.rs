//! Periode laporan (D-33, D-88): satu minggu Senin–Minggu atau satu bulan kalender, dalam WIB.

use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::kedatangan::domain::RentangWaktu;

const HARI_SEMINGGU: i64 = 7;
/// 1 Januari 1970 jatuh pada Kamis: hari ke-3 bila Senin hari ke-0.
const KAMIS_SEJAK_SENIN: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Periode {
    /// Minggu Senin–Minggu yang memuat tanggal ini.
    Mingguan(Tanggal),
    Bulanan {
        tahun: i32,
        bulan: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("bulan tidak ada di kalender")]
pub struct BulanTidakSah;

impl KodeKesalahan for BulanTidakSah {
    fn kode(&self) -> &'static str {
        "bulan_tidak_sah"
    }
}

impl Periode {
    pub fn bulanan(tahun: i32, bulan: u8) -> Result<Self, BulanTidakSah> {
        Tanggal::dari(tahun, bulan, 1).map_err(|_| BulanTidakSah)?;
        Ok(Self::Bulanan { tahun, bulan })
    }

    pub fn tanggal_awal(self) -> Tanggal {
        match self {
            Self::Mingguan(tanggal) => senin_dari(tanggal),
            Self::Bulanan { tahun, bulan } => awal_bulan(tahun, bulan),
        }
    }

    /// Tanggal terakhir yang ikut (inklusif).
    pub fn tanggal_akhir(self) -> Tanggal {
        match self {
            Self::Mingguan(tanggal) => geser(senin_dari(tanggal), HARI_SEMINGGU - 1),
            Self::Bulanan { tahun, bulan } => {
                awal_bulan_berikutnya(tahun, bulan).sehari_sebelumnya()
            }
        }
    }

    /// Dari 00.00 WIB tanggal awal sampai sebelum 00.00 WIB sesudah tanggal akhir.
    pub fn rentang(self) -> RentangWaktu {
        RentangWaktu {
            awal: self.tanggal_awal().awal_hari_wib(),
            akhir: self.tanggal_akhir().besok().awal_hari_wib(),
        }
    }

    /// Untuk nama file dan log ekspor, misalnya `2026-12-01..2026-12-31`.
    pub fn label(self) -> String {
        format!(
            "{}..{}",
            iso(self.tanggal_awal()),
            iso(self.tanggal_akhir())
        )
    }
}

pub fn iso(tanggal: Tanggal) -> String {
    let (tahun, bulan, hari) = (tanggal.tahun(), tanggal.bulan(), tanggal.hari());
    format!("{tahun:04}-{bulan:02}-{hari:02}")
}

fn hari_sejak_epoch(tanggal: Tanggal) -> i64 {
    awal_bulan(1970, 1).hari_sampai(tanggal)
}

fn geser(tanggal: Tanggal, hari: i64) -> Tanggal {
    Tanggal::dari_hari_sejak_epoch(hari_sejak_epoch(tanggal) + hari)
}

fn senin_dari(tanggal: Tanggal) -> Tanggal {
    let hari_ke = (hari_sejak_epoch(tanggal) + KAMIS_SEJAK_SENIN).rem_euclid(HARI_SEMINGGU);
    geser(tanggal, -hari_ke)
}

/// Bulan sudah diperiksa saat periode dibuat; tanggal 1 selalu ada.
fn awal_bulan(tahun: i32, bulan: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, 1).unwrap_or(Tanggal::dari_hari_sejak_epoch(0))
}

fn awal_bulan_berikutnya(tahun: i32, bulan: u8) -> Tanggal {
    match bulan {
        12 => awal_bulan(tahun + 1, 1),
        _ => awal_bulan(tahun, bulan + 1),
    }
}

#[cfg(test)]
#[path = "periode_tests.rs"]
mod tests;
