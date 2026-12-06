use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> TanggalDaftar {
    TanggalDaftar::dari(tahun, bulan, hari).unwrap()
}

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

mod san_02_nomor_santri {
    use super::*;

    #[test]
    fn menyusun_tanggal_kode_dpd_dan_urutan_tiga_digit() {
        let nomor = NomorSantri::baru(&tanggal(2026, 11, 29), &kode("3517"), 1).unwrap();

        assert_eq!(nomor.nilai(), "2611293517001");
    }

    #[test]
    fn urutan_terakhir_adalah_999() {
        let nomor = NomorSantri::baru(&tanggal(2026, 1, 5), &kode("3507"), URUTAN_TERAKHIR);

        assert_eq!(nomor.unwrap().nilai(), "2601053507999");
    }

    #[test]
    fn menolak_urutan_di_luar_1_sampai_999() {
        for urutan in [0, URUTAN_TERAKHIR + 1] {
            let hasil = NomorSantri::baru(&tanggal(2026, 1, 5), &kode("3507"), urutan);

            assert_eq!(hasil.unwrap_err().kode(), "urutan_nomor_habis");
        }
    }

    #[test]
    fn menolak_kode_yang_bukan_kabkota() {
        let hasil = NomorSantri::baru(&tanggal(2026, 1, 5), &kode("35"), 1);

        assert_eq!(hasil.unwrap_err().kode(), "bukan_kabkota");
    }

    #[test]
    fn membaca_nomor_yang_sah_tanpa_mengubahnya() {
        let nomor = NomorSantri::dari("2611293517001").unwrap();

        assert_eq!(nomor.nilai(), "2611293517001");
    }

    #[test]
    fn menolak_nomor_yang_tidak_sah() {
        let salah = [
            "261129351700",   // 12 digit
            "26112935170011", // 14 digit
            "26112935170a1",  // bukan angka
            "2613293517001",  // bulan 13
            "2602303517001",  // 30 Februari
            "2611293517000",  // urutan 000
        ];
        for nilai in salah {
            let hasil = NomorSantri::dari(nilai);

            assert_eq!(
                hasil.unwrap_err().kode(),
                "nomor_santri_tidak_valid",
                "{nilai}"
            );
        }
    }
}
