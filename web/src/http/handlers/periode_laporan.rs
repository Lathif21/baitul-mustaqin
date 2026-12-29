//! Isian periode laporan dari URL (D-33, D-88): `periode=mingguan&tanggal=YYYY-MM-DD` atau
//! `periode=bulanan&bulan=YYYY-MM`. Tanpa `periode` berarti tanpa rentang.

use laravel::time::civil::Date;

use crate::features::laporan::domain::Periode;
use crate::waktu::ke_tanggal;

pub const PESAN_PERIODE: &str = "Pilih minggu atau bulan laporan dengan benar.";

#[laravel::query]
pub struct IsianPeriode {
    periode: Option<String>,
    tanggal: Option<String>,
    bulan: Option<String>,
}

#[derive(Debug)]
pub struct PeriodeTidakTerbaca;

/// `Ok(None)` bila periode tidak dipilih.
pub fn baca_periode(isian: &IsianPeriode) -> Result<Option<Periode>, PeriodeTidakTerbaca> {
    match isian.periode.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some("mingguan") => mingguan(isian.tanggal.as_deref()).map(Some),
        Some("bulanan") => bulanan(isian.bulan.as_deref()).map(Some),
        Some(_) => Err(PeriodeTidakTerbaca),
    }
}

fn mingguan(tanggal: Option<&str>) -> Result<Periode, PeriodeTidakTerbaca> {
    let tanggal: Option<Date> = tanggal.and_then(|teks| teks.trim().parse().ok());
    let tanggal = tanggal.and_then(|tanggal| ke_tanggal(tanggal).ok());
    tanggal.map(Periode::Mingguan).ok_or(PeriodeTidakTerbaca)
}

fn bulanan(bulan: Option<&str>) -> Result<Periode, PeriodeTidakTerbaca> {
    let (tahun, bulan) = bulan
        .and_then(|teks| teks.trim().split_once('-'))
        .ok_or(PeriodeTidakTerbaca)?;
    let tahun: i32 = tahun.parse().map_err(|_| PeriodeTidakTerbaca)?;
    let bulan: u8 = bulan.parse().map_err(|_| PeriodeTidakTerbaca)?;
    Periode::bulanan(tahun, bulan).map_err(|_| PeriodeTidakTerbaca)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bersama::Tanggal;

    fn isian(periode: &str, tanggal: &str, bulan: &str) -> IsianPeriode {
        let ada = |teks: &str| (!teks.is_empty()).then(|| teks.to_owned());
        IsianPeriode {
            periode: ada(periode),
            tanggal: ada(tanggal),
            bulan: ada(bulan),
        }
    }

    #[test]
    fn d_33_membaca_minggu_bulan_dan_tanpa_periode() {
        let minggu = baca_periode(&isian("mingguan", "2026-12-27", "")).unwrap();
        let bulan = baca_periode(&isian("bulanan", "", "2026-12")).unwrap();

        let tanggal = Tanggal::dari(2026, 12, 27).unwrap();
        assert_eq!(minggu, Some(Periode::Mingguan(tanggal)));
        assert_eq!(bulan, Periode::bulanan(2026, 12).ok());
        assert_eq!(baca_periode(&isian("", "", "")).unwrap(), None);
    }

    #[test]
    fn d_33_isian_periode_yang_salah_tidak_terbaca() {
        assert!(baca_periode(&isian("bulanan", "", "2026-13")).is_err());
        assert!(baca_periode(&isian("mingguan", "27-12-2026", "")).is_err());
        assert!(baca_periode(&isian("tahunan", "", "")).is_err());
    }
}
