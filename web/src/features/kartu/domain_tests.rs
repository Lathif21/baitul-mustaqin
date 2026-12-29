use super::*;

fn alamat_lengkap() -> AlamatKartu {
    AlamatKartu {
        detail: Some("Jl. Melati 5".to_owned()),
        rt: Some("001".to_owned()),
        rw: Some("002".to_owned()),
        desa: Some("Sumbersari".to_owned()),
        kecamatan: Some("Lowokwaru".to_owned()),
        kabkota: Some("Kota Malang".to_owned()),
        provinsi: Some("Jawa Timur".to_owned()),
    }
}

fn isi(nomor: Option<&str>, is_ada_foto: bool) -> IsiKartu {
    IsiKartu {
        santri_id: "0193f3a0-0000-7000-8000-000000000501".to_owned(),
        nomor: nomor.map(str::to_owned),
        nama: "Santri Uji".to_owned(),
        jenis_kelamin: JenisKelamin::L,
        tempat_lahir: None,
        tanggal_lahir: None,
        pekerjaan: None,
        alamat: AlamatKartu::default(),
        is_ada_foto,
    }
}

mod krt_01_alamat_kartu {
    use super::*;

    #[test]
    fn dipecah_per_wilayah_dari_alamat_sampai_provinsi() {
        let baris = alamat_lengkap().baris();

        assert_eq!(
            baris,
            [
                "Jl. Melati 5",
                "RT 001/RW 002",
                "Desa/Kel. Sumbersari",
                "Kec. Lowokwaru",
                "Kota Malang",
                "Jawa Timur",
            ]
        );
    }

    #[test]
    fn baris_tanpa_isi_disembunyikan() {
        let alamat = AlamatKartu {
            kabkota: Some("Kota Malang".to_owned()),
            ..AlamatKartu::default()
        };

        assert_eq!(alamat.baris(), ["Kota Malang"]);
    }

    #[test]
    fn rt_tanpa_rw_tetap_ditulis_dengan_tanda_kosong() {
        let alamat = AlamatKartu {
            rt: Some("003".to_owned()),
            ..AlamatKartu::default()
        };

        assert_eq!(alamat.baris(), ["RT 003/RW -"]);
    }
}

mod krt_01_syarat_cetak {
    use super::*;

    #[test]
    fn boleh_dicetak_bila_ada_foto_dan_nomor_santri() {
        let kartu = isi(Some("2612133507001"), true);

        assert!(kartu.alasan_tidak_bisa_cetak().is_empty());
    }

    #[test]
    fn tanpa_foto_tidak_bisa_dicetak() {
        let kartu = isi(Some("2612133507001"), false);

        assert_eq!(
            kartu.alasan_tidak_bisa_cetak(),
            [AlasanTidakBisaCetak::FotoBelumAda]
        );
    }

    #[test]
    fn tanpa_nomor_santri_tidak_bisa_dicetak_karena_qr_kosong() {
        let kartu = isi(None, false);

        assert_eq!(
            kartu.alasan_tidak_bisa_cetak(),
            [
                AlasanTidakBisaCetak::NomorSantriBelumAda,
                AlasanTidakBisaCetak::FotoBelumAda
            ]
        );
    }

    #[test]
    fn kode_alasan_stabil_untuk_pesan_tampilan() {
        let kode = [
            AlasanTidakBisaCetak::NomorSantriBelumAda.kode(),
            AlasanTidakBisaCetak::FotoBelumAda.kode(),
        ];

        assert_eq!(kode, ["nomor_santri_belum_ada", "foto_belum_ada"]);
    }
}
