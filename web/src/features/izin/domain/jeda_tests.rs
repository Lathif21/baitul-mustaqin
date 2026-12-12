use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

mod op_02_jeda_satu_bulan {
    use super::*;

    #[test]
    fn boleh_masuk_pada_tanggal_yang_sama_bulan_berikutnya() {
        assert_eq!(
            tanggal_boleh_masuk(tanggal(2026, 3, 15)),
            tanggal(2026, 4, 15)
        );
        assert_eq!(
            tanggal_boleh_masuk(tanggal(2026, 12, 5)),
            tanggal(2027, 1, 5)
        );
    }

    #[test]
    fn tanggal_yang_tidak_ada_menjadi_akhir_bulan_itu() {
        assert_eq!(
            tanggal_boleh_masuk(tanggal(2027, 1, 31)),
            tanggal(2027, 2, 28)
        );
        assert_eq!(
            tanggal_boleh_masuk(tanggal(2028, 1, 31)),
            tanggal(2028, 2, 29)
        );
        assert_eq!(
            tanggal_boleh_masuk(tanggal(2026, 3, 31)),
            tanggal(2026, 4, 30)
        );
    }
}

mod izn_01_peringatan_jeda {
    use super::*;

    #[test]
    fn tanpa_kedatangan_sebelumnya_tidak_ada_peringatan() {
        assert_eq!(peringatan_jeda(None, tanggal(2026, 12, 12)), None);
    }

    #[test]
    fn jeda_belum_terpenuhi_memberi_tanggal_paling_awal_boleh_masuk() {
        let keluar = Some(tanggal(2026, 11, 20));

        assert_eq!(
            peringatan_jeda(keluar, tanggal(2026, 12, 12)),
            Some(tanggal(2026, 12, 20))
        );
    }

    #[test]
    fn jeda_terpenuhi_tepat_pada_tanggal_boleh_masuk() {
        let keluar = Some(tanggal(2026, 11, 12));

        assert_eq!(peringatan_jeda(keluar, tanggal(2026, 12, 12)), None);
    }
}
