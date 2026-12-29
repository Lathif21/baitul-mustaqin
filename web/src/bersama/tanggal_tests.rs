use std::time::{Duration, SystemTime};

use super::*;

fn pada_utc(detik_sejak_epoch: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik_sejak_epoch)
}

mod san_02_tanggal_wib {
    use super::*;

    #[test]
    fn memakai_tanggal_wib_bukan_tanggal_utc() {
        // 2026-12-06 17:30 UTC = 2026-12-07 00:30 WIB.
        let tanggal = Tanggal::wib_pada(pada_utc(1_796_578_200));

        assert_eq!(tanggal, Tanggal::dari(2026, 12, 7).unwrap());
    }

    #[test]
    fn sebelum_tengah_malam_wib_masih_tanggal_yang_sama() {
        // 2026-12-06 16:59 UTC = 2026-12-06 23:59 WIB.
        let tanggal = Tanggal::wib_pada(pada_utc(1_796_576_340));

        assert_eq!(tanggal, Tanggal::dari(2026, 12, 6).unwrap());
    }

    #[test]
    fn menghitung_29_februari_di_tahun_kabisat() {
        // 2028-02-29 00:00 WIB = 2028-02-28 17:00 UTC.
        let tanggal = Tanggal::wib_pada(pada_utc(1_835_370_000));

        assert_eq!(tanggal, Tanggal::dari(2028, 2, 29).unwrap());
    }

    #[test]
    fn menolak_tanggal_yang_tidak_ada_di_kalender() {
        for (tahun, bulan, hari) in [(2026, 2, 29), (2026, 13, 1), (2026, 4, 31), (2026, 1, 0)] {
            assert!(Tanggal::dari(tahun, bulan, hari).is_err());
        }
        assert!(Tanggal::dari(2028, 2, 29).is_ok());
    }
}

mod san_04_sehari_sebelumnya {
    use super::*;

    fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
        Tanggal::dari(tahun, bulan, hari).unwrap()
    }

    #[test]
    fn mundur_satu_hari_di_bulan_yang_sama() {
        assert_eq!(
            tanggal(2026, 12, 6).sehari_sebelumnya(),
            tanggal(2026, 12, 5)
        );
    }

    #[test]
    fn mundur_ke_hari_terakhir_bulan_sebelumnya() {
        assert_eq!(
            tanggal(2028, 3, 1).sehari_sebelumnya(),
            tanggal(2028, 2, 29)
        );
        assert_eq!(
            tanggal(2026, 5, 1).sehari_sebelumnya(),
            tanggal(2026, 4, 30)
        );
    }

    #[test]
    fn mundur_ke_31_desember_tahun_sebelumnya() {
        assert_eq!(
            tanggal(2027, 1, 1).sehari_sebelumnya(),
            tanggal(2026, 12, 31)
        );
    }
}

mod ked_05_selisih_hari {
    use super::*;

    fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
        Tanggal::dari(tahun, bulan, hari).unwrap()
    }

    #[test]
    fn menghitung_hari_melewati_akhir_tahun_dan_februari_kabisat() {
        assert_eq!(tanggal(2027, 12, 20).hari_sampai(tanggal(2028, 3, 1)), 72);
    }

    #[test]
    fn tanggal_yang_lebih_awal_memberi_selisih_negatif() {
        assert_eq!(tanggal(2026, 12, 17).hari_sampai(tanggal(2026, 12, 16)), -1);
    }
}

mod kmr_02_batas_hari_wib {
    use super::*;

    fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
        Tanggal::dari(tahun, bulan, hari).unwrap()
    }

    #[test]
    fn besok_melewati_akhir_tahun() {
        assert_eq!(tanggal(2026, 12, 31).besok(), tanggal(2027, 1, 1));
    }

    #[test]
    fn awal_hari_wib_adalah_pukul_17_utc_hari_sebelumnya() {
        let awal = tanggal(2026, 12, 13).awal_hari_wib();

        let detik = awal
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert_eq!(detik, 1_797_094_800);
    }
}
