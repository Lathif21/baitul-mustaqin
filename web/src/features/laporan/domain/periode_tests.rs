use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

mod d_33_periode_laporan {
    use super::*;

    #[test]
    fn mingguan_dari_senin_sampai_minggu_yang_memuat_tanggal() {
        // 27 Desember 2026 hari Minggu.
        let periode = Periode::Mingguan(tanggal(2026, 12, 27));

        assert_eq!(periode.tanggal_awal(), tanggal(2026, 12, 21));
        assert_eq!(periode.tanggal_akhir(), tanggal(2026, 12, 27));
    }

    #[test]
    fn mingguan_bisa_melewati_pergantian_tahun() {
        let periode = Periode::Mingguan(tanggal(2027, 1, 1));

        assert_eq!(periode.label(), "2026-12-28..2027-01-03");
    }

    #[test]
    fn bulanan_sampai_hari_terakhir_bulan() {
        let februari = Periode::bulanan(2028, 2).unwrap();
        let desember = Periode::bulanan(2026, 12).unwrap();

        assert_eq!(februari.tanggal_akhir(), tanggal(2028, 2, 29));
        assert_eq!(desember.label(), "2026-12-01..2026-12-31");
    }

    #[test]
    fn menolak_bulan_di_luar_kalender() {
        assert_eq!(Periode::bulanan(2026, 13), Err(BulanTidakSah));
    }

    #[test]
    fn rentang_dari_awal_hari_wib_sampai_sesudah_tanggal_akhir() {
        let periode = Periode::Mingguan(tanggal(2026, 12, 27));

        let rentang = periode.rentang();

        assert_eq!(rentang.awal, tanggal(2026, 12, 21).awal_hari_wib());
        assert_eq!(rentang.akhir, tanggal(2026, 12, 28).awal_hari_wib());
    }
}
