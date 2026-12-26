use std::time::{Duration, SystemTime};

use super::*;

/// Detik sejak epoch untuk waktu UTC yang ditulis di tes.
fn pada(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik)
}

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

/// 2026-12-13T00:00:00Z.
const TIGA_BELAS_DESEMBER_UTC: u64 = 1_797_120_000;

mod kmr_02_riwayat_penghuni_kamar {
    use super::*;

    #[test]
    fn waktu_tertentu_menjadi_satu_menit_penuh() {
        let waktu = pada(TIGA_BELAS_DESEMBER_UTC + 75);

        let rentang = PilihanRiwayat::PadaWaktu(waktu).rentang().unwrap();

        assert_eq!(rentang.awal, pada(TIGA_BELAS_DESEMBER_UTC + 60));
        assert_eq!(rentang.akhir, pada(TIGA_BELAS_DESEMBER_UTC + 120));
    }

    #[test]
    fn rentang_tanggal_dari_awal_hari_wib_sampai_awal_hari_sesudahnya() {
        let pilihan = PilihanRiwayat::Rentang {
            dari: tanggal(2026, 12, 13),
            sampai: tanggal(2026, 12, 14),
        };

        let rentang = pilihan.rentang().unwrap();

        let tujuh_jam = 7 * 60 * 60;
        assert_eq!(rentang.awal, pada(TIGA_BELAS_DESEMBER_UTC - tujuh_jam));
        let dua_hari = 2 * 24 * 60 * 60;
        assert_eq!(
            rentang.akhir,
            pada(TIGA_BELAS_DESEMBER_UTC + dua_hari - tujuh_jam)
        );
    }

    #[test]
    fn satu_tanggal_yang_sama_adalah_rentang_sehari() {
        let hari = tanggal(2026, 12, 31);
        let pilihan = PilihanRiwayat::Rentang {
            dari: hari,
            sampai: hari,
        };

        let rentang = pilihan.rentang().unwrap();

        let sehari = Duration::from_secs(24 * 60 * 60);
        assert_eq!(rentang.akhir.duration_since(rentang.awal).unwrap(), sehari);
    }

    #[test]
    fn menolak_tanggal_sampai_sebelum_tanggal_dari() {
        let pilihan = PilihanRiwayat::Rentang {
            dari: tanggal(2026, 12, 14),
            sampai: tanggal(2026, 12, 13),
        };

        assert_eq!(pilihan.rentang(), Err(PilihanTidakSah::SampaiSebelumDari));
    }

    #[test]
    fn menerima_rentang_31_hari_dan_menolak_yang_lebih_panjang() {
        let rentang = |sampai| PilihanRiwayat::Rentang {
            dari: tanggal(2026, 12, 1),
            sampai,
        };

        assert!(rentang(tanggal(2026, 12, 31)).rentang().is_ok());
        assert_eq!(
            rentang(tanggal(2027, 1, 1)).rentang(),
            Err(PilihanTidakSah::TerlaluPanjang)
        );
    }

    #[test]
    fn setiap_penolakan_rentang_punya_kode_stabil() {
        assert_eq!(
            PilihanTidakSah::SampaiSebelumDari.kode(),
            "rentang_terbalik"
        );
        assert_eq!(
            PilihanTidakSah::TerlaluPanjang.kode(),
            "rentang_terlalu_panjang"
        );
    }
}
