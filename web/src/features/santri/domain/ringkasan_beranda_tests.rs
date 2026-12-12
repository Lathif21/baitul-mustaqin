use super::*;
use crate::features::wilayah::domain::KodeWilayah;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

mod d_68_bulan_wib {
    use super::*;

    #[test]
    fn bulan_sesudah_desember_adalah_januari_tahun_berikutnya() {
        let bulan = BulanWib::dari_tanggal(tanggal(2026, 12, 12));

        assert_eq!((bulan.tahun(), bulan.bulan()), (2026, 12));
        assert_eq!(
            bulan.berikutnya(),
            BulanWib::dari_tanggal(tanggal(2027, 1, 1))
        );
    }

    #[test]
    fn bulan_lalu_dari_januari_adalah_desember_tahun_sebelumnya() {
        let januari = BulanWib::dari_tanggal(tanggal(2027, 1, 31));

        assert_eq!(
            januari.sebelumnya(),
            BulanWib::dari_tanggal(tanggal(2026, 12, 1))
        );
        assert_eq!(januari.sebelumnya().berikutnya(), januari);
    }
}

mod d_68_tahun_grafik {
    use super::*;

    #[test]
    fn pilihan_dari_tahun_ini_mundur_sampai_tahun_santri_baru_pertama() {
        let tahun = tahun_grafik(None, Some(2024), 2026);

        assert_eq!(tahun.terpilih, 2026);
        assert_eq!(tahun.pilihan, vec![2026, 2025, 2024]);
    }

    #[test]
    fn tahun_yang_diminta_dipakai_bila_ada_di_pilihan() {
        assert_eq!(tahun_grafik(Some(2025), Some(2024), 2026).terpilih, 2025);
    }

    #[test]
    fn tahun_di_luar_pilihan_memakai_tahun_ini() {
        assert_eq!(tahun_grafik(Some(2023), Some(2024), 2026).terpilih, 2026);
        assert_eq!(tahun_grafik(Some(2027), Some(2024), 2026).terpilih, 2026);
    }

    #[test]
    fn tanpa_santri_baru_hanya_tahun_ini() {
        assert_eq!(tahun_grafik(Some(2025), None, 2026).pilihan, vec![2026]);
    }
}

mod d_68_tingkat_sebaran {
    use super::*;

    #[test]
    fn admin_per_kabkota_dan_dpd_per_kecamatan() {
        let dpd = CakupanWilayah::Kabkota(KodeWilayah::dari("3507").unwrap());

        assert_eq!(
            TingkatSebaran::untuk(&CakupanWilayah::Semua),
            TingkatSebaran::Kabkota
        );
        assert_eq!(TingkatSebaran::untuk(&dpd), TingkatSebaran::Kecamatan);
    }
}
