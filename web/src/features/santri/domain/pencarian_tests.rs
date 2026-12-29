use super::*;

fn tanggal() -> Tanggal {
    Tanggal::dari(1999, 3, 12).unwrap()
}

mod san_03_kata_kunci_pencarian {
    use super::*;

    #[test]
    fn tiga_belas_angka_adalah_nomor_santri() {
        let kata = KataKunciSantri::dari(" 2612063507001 ", None).unwrap();

        assert_eq!(
            kata,
            KataKunciSantri::Nomor(NomorSantri::dari("2612063507001").unwrap())
        );
    }

    #[test]
    fn enam_belas_angka_adalah_nik() {
        let kata = KataKunciSantri::dari("3507011203990001", None).unwrap();

        assert_eq!(
            kata,
            KataKunciSantri::Nik(Nik::dari("3507011203990001").unwrap())
        );
    }

    #[test]
    fn lima_belas_angka_juga_nik() {
        let kata = KataKunciSantri::dari("350701120399001", None).unwrap();

        assert_eq!(
            kata,
            KataKunciSantri::Nik(Nik::dari("350701120399001").unwrap())
        );
    }

    #[test]
    fn nama_dirapikan_dan_memerlukan_tanggal_lahir() {
        let kata = KataKunciSantri::dari("  Ahmad   Sintetis ", Some(tanggal())).unwrap();
        let tanpa_tanggal = KataKunciSantri::dari("Ahmad", None);

        let nama = "Ahmad Sintetis".to_owned();
        let harapan = KataKunciSantri::NamaTanggalLahir {
            nama,
            tanggal_lahir: tanggal(),
        };
        assert_eq!(kata, harapan);
        assert_eq!(tanpa_tanggal, Err(KataKunciTidakSah::TanggalLahirWajib));
    }

    #[test]
    fn menolak_kata_kunci_terlalu_pendek_atau_nomor_yang_tidak_valid() {
        let pendek = KataKunciSantri::dari(" a ", Some(tanggal()));
        let nomor = KataKunciSantri::dari("2613063507001", None);

        assert_eq!(pendek, Err(KataKunciTidakSah::TerlaluPendek));
        assert_eq!(nomor, Err(KataKunciTidakSah::NomorTidakValid));
    }

    #[test]
    fn debug_tidak_menampilkan_isi_kata_kunci() {
        let kata = KataKunciSantri::dari("Ahmad", Some(tanggal())).unwrap();

        assert_eq!(format!("{kata:?}"), "KataKunciSantri::NamaTanggalLahir(..)");
    }
}
