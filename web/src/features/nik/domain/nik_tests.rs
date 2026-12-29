use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn pembanding(tanggal_lahir: Tanggal, jenis_kelamin: JenisKelamin) -> DataPembanding {
    DataPembanding {
        tanggal_lahir,
        jenis_kelamin,
    }
}

mod nik_01_bentuk_nik {
    use super::*;

    #[test]
    fn menerima_16_digit_dan_membaca_kode_kecamatan() {
        let nik = Nik::dari(" 3507011203990001 ").unwrap();

        assert_eq!(nik.nilai(), "3507011203990001");
        assert_eq!(nik.kode_kecamatan().nilai(), "350701");
    }

    #[test]
    fn menerima_15_digit_dengan_struktur_yang_sama() {
        let nik = Nik::dari("350701120399001").unwrap();

        assert_eq!(nik.nilai(), "350701120399001");
        assert_eq!(nik.kode_kecamatan().nilai(), "350701");
    }

    #[test]
    fn menolak_yang_bukan_15_atau_16_digit() {
        for salah in [
            "35070112039900",
            "35070112039900011",
            "35070112039900a1",
            "35070112039900a",
            "",
        ] {
            assert_eq!(
                Nik::dari(salah).unwrap_err().kode(),
                "nik_panjang_tidak_sah"
            );
        }
    }
}

mod nik_01_nik_15_digit {
    use super::*;

    fn cek(nik: &str, data: &DataPembanding) -> Vec<BagianTidakCocok> {
        Nik::dari(nik).unwrap().bagian_tidak_cocok(data)
    }

    #[test]
    fn tanggal_lahir_dan_jenis_kelamin_dibaca_di_digit_7_sampai_12() {
        let putra = pembanding(tanggal(1999, 3, 12), JenisKelamin::L);
        let putri = pembanding(tanggal(2001, 7, 5), JenisKelamin::P);

        assert_eq!(cek("350701120399001", &putra), []);
        assert_eq!(cek("350701450701002", &putri), []);
    }

    #[test]
    fn menyebut_bagian_yang_tidak_cocok_seperti_nik_16_digit() {
        let data = pembanding(tanggal(1999, 3, 12), JenisKelamin::P);

        assert_eq!(
            cek("350701130399001", &data),
            [
                BagianTidakCocok::TanggalLahir,
                BagianTidakCocok::JenisKelamin
            ]
        );
    }
}

mod nik_01_kecocokan_data {
    use super::*;

    fn cek(nik: &str, data: &DataPembanding) -> Vec<BagianTidakCocok> {
        Nik::dari(nik).unwrap().bagian_tidak_cocok(data)
    }

    #[test]
    fn cocok_untuk_putra_dengan_tanggal_lahir_apa_adanya() {
        let data = pembanding(tanggal(1999, 3, 12), JenisKelamin::L);

        assert_eq!(cek("3507011203990001", &data), []);
    }

    #[test]
    fn cocok_untuk_putri_dengan_tanggal_ditambah_40() {
        let data = pembanding(tanggal(2001, 7, 5), JenisKelamin::P);

        assert_eq!(cek("3507014507010002", &data), []);
    }

    #[test]
    fn menyebut_tanggal_lahir_bila_hari_bulan_atau_tahun_berbeda() {
        let data = pembanding(tanggal(1999, 3, 12), JenisKelamin::L);

        for nik in ["3507011303990001", "3507011204990001", "3507011203980001"] {
            assert_eq!(cek(nik, &data), [BagianTidakCocok::TanggalLahir], "{nik}");
        }
    }

    #[test]
    fn menyebut_jenis_kelamin_bila_penanda_putri_tidak_sesuai() {
        let putri = pembanding(tanggal(1999, 3, 12), JenisKelamin::P);
        let putra = pembanding(tanggal(2001, 7, 5), JenisKelamin::L);

        assert_eq!(
            cek("3507011203990001", &putri),
            [BagianTidakCocok::JenisKelamin]
        );
        assert_eq!(
            cek("3507014507010002", &putra),
            [BagianTidakCocok::JenisKelamin]
        );
    }

    #[test]
    fn menyebut_semua_bagian_yang_tidak_cocok_sekaligus() {
        let data = pembanding(tanggal(1999, 3, 12), JenisKelamin::P);

        let bagian = cek("3507011303990001", &data);

        assert_eq!(
            bagian,
            [
                BagianTidakCocok::TanggalLahir,
                BagianTidakCocok::JenisKelamin
            ]
        );
    }
}

mod nik_04_status_nik {
    use super::*;

    #[test]
    fn kode_status_stabil_dan_bisa_dibaca_kembali() {
        let kode = StatusNik::SEMUA.map(StatusNik::kode);

        assert_eq!(
            kode,
            ["belum_diisi", "valid_lokal", "terverifikasi_dukcapil"]
        );
        for status in StatusNik::SEMUA {
            assert_eq!(StatusNik::dari_kode(status.kode()), Some(status));
        }
    }
}

mod imp_02_jenis_kelamin_dari_nik {
    use super::*;

    fn dari(nik: &str) -> Option<JenisKelamin> {
        Nik::dari(nik).unwrap().jenis_kelamin()
    }

    #[test]
    fn tanggal_1_sampai_31_putra_dan_41_sampai_71_putri() {
        assert_eq!(dari("3507011203990001"), Some(JenisKelamin::L));
        assert_eq!(dari("3507013103990001"), Some(JenisKelamin::L));
        assert_eq!(dari("3507015203990001"), Some(JenisKelamin::P));
        assert_eq!(dari("3507017103990001"), Some(JenisKelamin::P));
    }

    #[test]
    fn tanggal_di_luar_rentang_tidak_menunjukkan_jenis_kelamin() {
        for nik in ["3507010003990001", "3507013203990001", "3507014003990001"] {
            assert_eq!(dari(nik), None, "{nik}");
        }
        assert_eq!(dari("3507017203990001"), None);
    }
}

mod imp_06_nik_lama_dengan_tanggal_lahir_tidak_lengkap {
    use super::*;

    fn cek(nik: &str, lahir: LahirDiketahui, jenis_kelamin: JenisKelamin) -> Vec<BagianTidakCocok> {
        let data = PembandingSebagian {
            lahir,
            jenis_kelamin,
        };
        Nik::dari(nik).unwrap().bagian_tidak_cocok_sebagian(&data)
    }

    #[test]
    fn tanggal_lengkap_dicek_seperti_nik_01() {
        let lahir = LahirDiketahui::Tanggal(tanggal(1999, 3, 13));

        let bagian = cek("3507011203990001", lahir, JenisKelamin::L);

        assert_eq!(bagian, vec![BagianTidakCocok::TanggalLahir]);
    }

    #[test]
    fn hanya_tahun_yang_dicek_bila_tanggal_lahir_hanya_tahun() {
        let cocok = cek(
            "3507011203990001",
            LahirDiketahui::Tahun(1999),
            JenisKelamin::L,
        );
        let beda = cek(
            "3507011203990001",
            LahirDiketahui::Tahun(1998),
            JenisKelamin::L,
        );

        assert!(cocok.is_empty());
        assert_eq!(beda, vec![BagianTidakCocok::TanggalLahir]);
    }

    #[test]
    fn tanggal_lahir_tak_terbaca_tidak_dicek_tetapi_jenis_kelamin_tetap() {
        let bagian = cek(
            "3507015203990001",
            LahirDiketahui::TidakDiketahui,
            JenisKelamin::L,
        );

        assert_eq!(bagian, vec![BagianTidakCocok::JenisKelamin]);
    }
}
