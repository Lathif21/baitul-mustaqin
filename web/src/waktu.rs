//! Konversi antara waktu domain (`SystemTime`, tanpa framework) dan waktu Laravel Rust
//! (`Timestamp`). Hanya dipakai di infrastruktur dan handler.

use std::time::{Duration, SystemTime};

use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime};
use laravel::time::tz;

use crate::bersama::Tanggal;

/// Waktu sekarang dari jam aplikasi, agar tes bisa memajukan waktu (`app.travel`).
pub fn sekarang() -> SystemTime {
    ke_waktu_sistem(laravel::now().timestamp())
}

/// Presisi detik cukup untuk masa kunci dan log.
pub fn ke_waktu_sistem(waktu: Timestamp) -> SystemTime {
    let detik = u64::try_from(waktu.as_second()).unwrap_or_default();
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik)
}

pub fn ke_timestamp(waktu: SystemTime) -> laravel::Result<Timestamp> {
    Ok(Timestamp::try_from(waktu)?)
}

/// WIB tidak memakai musim panas, jadi selisih tetap +07.00 tanpa basis data zona waktu.
const SELISIH_WIB_JAM: i8 = 7;

/// Awal tanggal itu (pukul 00.00) menurut WIB, misalnya untuk filter tanggal di layar.
pub fn awal_hari_wib(tanggal: Date) -> laravel::Result<SystemTime> {
    let awal = tz::offset(SELISIH_WIB_JAM).to_timestamp(tanggal.at(0, 0, 0, 0))?;
    Ok(ke_waktu_sistem(awal))
}

/// Isian `datetime-local` (`2026-12-01T08:30`) yang diketik dalam WIB; selain itu kosong.
pub fn dari_menit_wib(teks: &str) -> Option<SystemTime> {
    let lokal: DateTime = teks.trim().parse().ok()?;
    let waktu = tz::offset(SELISIH_WIB_JAM).to_timestamp(lokal).ok()?;
    Some(ke_waktu_sistem(waktu))
}

/// Waktu sebagai isian `datetime-local` dalam WIB (`2026-12-01T08:30`), kebalikan
/// `dari_menit_wib`.
pub fn ke_menit_wib(waktu: SystemTime) -> laravel::Result<String> {
    let lokal = tz::offset(SELISIH_WIB_JAM).to_datetime(ke_timestamp(waktu)?);
    Ok(lokal.strftime("%Y-%m-%dT%H:%M").to_string())
}

/// Waktu untuk dibaca orang dalam WIB (`13-12-2026 08:15`, UI-02), misalnya di file laporan.
pub fn ke_teks_wib(waktu: SystemTime) -> laravel::Result<String> {
    let lokal = tz::offset(SELISIH_WIB_JAM).to_datetime(ke_timestamp(waktu)?);
    Ok(lokal.strftime("%d-%m-%Y %H:%M").to_string())
}

/// Tanggal kalender domain sebagai `date` untuk query.
pub fn ke_date(tanggal: &Tanggal) -> laravel::Result<Date> {
    let tahun = i16::try_from(tanggal.tahun())?;
    let bulan = i8::try_from(tanggal.bulan())?;
    let hari = i8::try_from(tanggal.hari())?;
    Ok(Date::new(tahun, bulan, hari)?)
}

/// `date` dari query sebagai tanggal kalender domain.
pub fn ke_tanggal(tanggal: Date) -> laravel::Result<Tanggal> {
    let bulan = u8::try_from(tanggal.month())?;
    let hari = u8::try_from(tanggal.day())?;
    Ok(Tanggal::dari(i32::from(tanggal.year()), bulan, hari)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_04_awal_hari_wib_adalah_pukul_17_utc_hari_sebelumnya() {
        let tanggal: Date = "2026-12-06".parse().unwrap();

        let awal = ke_timestamp(awal_hari_wib(tanggal).unwrap()).unwrap();

        assert_eq!(awal.to_string(), "2026-12-05T17:00:00Z");
    }

    #[test]
    fn kmr_02_waktu_utc_menjadi_isian_menit_wib() {
        let waktu = ke_waktu_sistem("2026-12-13T01:15:30Z".parse().unwrap());

        assert_eq!(ke_menit_wib(waktu).unwrap(), "2026-12-13T08:15");
    }

    #[test]
    fn ked_04_isian_menit_wib_menjadi_utc() {
        let waktu = dari_menit_wib("2026-12-01T08:30").unwrap();

        assert_eq!(
            ke_timestamp(waktu).unwrap().to_string(),
            "2026-12-01T01:30:00Z"
        );
        assert!(dari_menit_wib("kemarin").is_none());
    }
}
