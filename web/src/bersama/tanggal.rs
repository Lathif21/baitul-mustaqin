use std::time::SystemTime;

use super::KodeKesalahan;

/// WIB tidak memakai musim panas: selisihnya tetap +07.00.
const SELISIH_WIB_DETIK: u64 = 7 * 60 * 60;
const DETIK_SEHARI: u64 = 24 * 60 * 60;

/// Tanggal kalender tanpa jam dan zona, misalnya tanggal pendaftaran santri (`YYMMDD` di nomor
/// santri: tanggal WIB saat disimpan, D-58) atau tanggal lahir.
/// Urutan perbandingan mengikuti kalender: tahun, lalu bulan, lalu hari.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tanggal {
    tahun: i32,
    bulan: u8,
    hari: u8,
}

#[derive(Debug, thiserror::Error)]
#[error("tanggal tidak ada di kalender")]
pub struct TanggalTidakValid;

impl KodeKesalahan for TanggalTidakValid {
    fn kode(&self) -> &'static str {
        "tanggal_tidak_valid"
    }
}

impl Tanggal {
    pub fn dari(tahun: i32, bulan: u8, hari: u8) -> Result<Self, TanggalTidakValid> {
        let ada = (1..=12).contains(&bulan) && (1..=jumlah_hari(tahun, bulan)).contains(&hari);
        if !ada {
            return Err(TanggalTidakValid);
        }
        Ok(Self { tahun, bulan, hari })
    }

    /// Tanggal WIB pada saat itu. Waktu sebelum 1970 tidak terjadi untuk pendaftaran baru.
    pub fn wib_pada(waktu: SystemTime) -> Self {
        let detik = waktu
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |lama| lama.as_secs());
        let hari = (detik + SELISIH_WIB_DETIK) / DETIK_SEHARI;
        dari_hari_sejak_epoch(i64::try_from(hari).unwrap_or(i64::MAX))
    }

    pub fn tahun(self) -> i32 {
        self.tahun
    }

    pub fn bulan(self) -> u8 {
        self.bulan
    }

    pub fn hari(self) -> u8 {
        self.hari
    }

    /// Tanggal ke-`hari` sejak 1 Januari 1970 (negatif untuk sebelumnya), misalnya dari nomor
    /// seri tanggal Excel saat impor (IMP-01).
    pub fn dari_hari_sejak_epoch(hari: i64) -> Self {
        dari_hari_sejak_epoch(hari)
    }

    /// Banyaknya hari dari tanggal ini sampai `akhir`; negatif bila `akhir` lebih awal.
    pub fn hari_sampai(self, akhir: Tanggal) -> i64 {
        hari_sejak_epoch(akhir) - hari_sejak_epoch(self)
    }

    /// Tanggal besok dari tanggal ini, misalnya akhir rentang tanggal yang inklusif (KMR-02).
    pub fn besok(self) -> Self {
        dari_hari_sejak_epoch(hari_sejak_epoch(self) + 1)
    }

    /// Pukul 00.00 WIB pada tanggal ini. Tanggal sebelum 1970 menjadi awal epoch.
    pub fn awal_hari_wib(self) -> SystemTime {
        let hari = u64::try_from(hari_sejak_epoch(self)).unwrap_or_default();
        let detik = (hari * DETIK_SEHARI).saturating_sub(SELISIH_WIB_DETIK);
        SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(detik)
    }

    /// Tanggal kemarin dari tanggal ini, misalnya akhir domisili lama saat pindah (SAN-04).
    pub fn sehari_sebelumnya(self) -> Self {
        match (self.bulan, self.hari) {
            (1, 1) => Self {
                tahun: self.tahun - 1,
                bulan: 12,
                hari: 31,
            },
            (bulan, 1) => Self {
                bulan: bulan - 1,
                hari: jumlah_hari(self.tahun, bulan - 1),
                ..self
            },
            (_, hari) => Self {
                hari: hari - 1,
                ..self
            },
        }
    }
}

/// Tanggal dari crate `aturan` (D-75); tanggal jiff selalu ada di kalender.
impl From<jiff::civil::Date> for Tanggal {
    fn from(tanggal: jiff::civil::Date) -> Self {
        Self {
            tahun: i32::from(tanggal.year()),
            bulan: tanggal.month().unsigned_abs(),
            hari: tanggal.day().unsigned_abs(),
        }
    }
}

fn jumlah_hari(tahun: i32, bulan: u8) -> u8 {
    match bulan {
        2 if is_kabisat(tahun) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_kabisat(tahun: i32) -> bool {
    (tahun % 4 == 0 && tahun % 100 != 0) || tahun % 400 == 0
}

/// Algoritme kalender sipil Howard Hinnant (`civil_from_days`).
fn dari_hari_sejak_epoch(hari: i64) -> Tanggal {
    let z = hari + 719_468;
    let era = z.div_euclid(146_097);
    let hari_era = z.rem_euclid(146_097);
    let tahun_era = (hari_era - hari_era / 1460 + hari_era / 36_524 - hari_era / 146_096) / 365;
    let hari_tahun = hari_era - (365 * tahun_era + tahun_era / 4 - tahun_era / 100);
    let bulan_maret = (5 * hari_tahun + 2) / 153;
    let tanggal = hari_tahun - (153 * bulan_maret + 2) / 5 + 1;
    let bulan = if bulan_maret < 10 {
        bulan_maret + 3
    } else {
        bulan_maret - 9
    };
    let tahun = tahun_era + era * 400 + i64::from(bulan <= 2);
    Tanggal {
        tahun: i32::try_from(tahun).unwrap_or(i32::MAX),
        bulan: u8::try_from(bulan).unwrap_or(1),
        hari: u8::try_from(tanggal).unwrap_or(1),
    }
}

/// Algoritme kalender sipil Howard Hinnant (`days_from_civil`), kebalikan fungsi di atas.
fn hari_sejak_epoch(tanggal: Tanggal) -> i64 {
    let bulan = i64::from(tanggal.bulan);
    let tahun = i64::from(tanggal.tahun) - i64::from(bulan <= 2);
    let era = tahun.div_euclid(400);
    let tahun_era = tahun.rem_euclid(400);
    let bulan_maret = (bulan + 9) % 12;
    let hari_tahun = (153 * bulan_maret + 2) / 5 + i64::from(tanggal.hari) - 1;
    let hari_era = tahun_era * 365 + tahun_era / 4 - tahun_era / 100 + hari_tahun;
    era * 146_097 + hari_era - 719_468
}

#[cfg(test)]
#[path = "tanggal_tests.rs"]
mod tests;
