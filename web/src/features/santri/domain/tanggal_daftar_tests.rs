use std::time::{Duration, SystemTime};

use super::*;

fn pada_utc(detik_sejak_epoch: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik_sejak_epoch)
}

mod san_02_tanggal_pendaftaran {
    use super::*;

    #[test]
    fn memakai_tanggal_wib_bukan_tanggal_utc() {
        // 2026-12-06 17:30 UTC = 2026-12-07 00:30 WIB.
        let tanggal = TanggalDaftar::wib_pada(pada_utc(1_796_578_200));

        assert_eq!(tanggal, TanggalDaftar::dari(2026, 12, 7).unwrap());
    }

    #[test]
    fn sebelum_tengah_malam_wib_masih_tanggal_yang_sama() {
        // 2026-12-06 16:59 UTC = 2026-12-06 23:59 WIB.
        let tanggal = TanggalDaftar::wib_pada(pada_utc(1_796_576_340));

        assert_eq!(tanggal, TanggalDaftar::dari(2026, 12, 6).unwrap());
    }

    #[test]
    fn menghitung_29_februari_di_tahun_kabisat() {
        // 2028-02-29 00:00 WIB = 2028-02-28 17:00 UTC.
        let tanggal = TanggalDaftar::wib_pada(pada_utc(1_835_370_000));

        assert_eq!(tanggal, TanggalDaftar::dari(2028, 2, 29).unwrap());
    }

    #[test]
    fn menolak_tanggal_yang_tidak_ada_di_kalender() {
        for (tahun, bulan, hari) in [(2026, 2, 29), (2026, 13, 1), (2026, 4, 31), (2026, 1, 0)] {
            assert!(TanggalDaftar::dari(tahun, bulan, hari).is_err());
        }
        assert!(TanggalDaftar::dari(2028, 2, 29).is_ok());
    }
}
