use super::*;

mod san_03_kata_kunci_pos {
    use super::*;

    #[test]
    fn tiga_belas_angka_dibaca_sebagai_nomor_santri() {
        let kata = KataKunciSantri::dari(" 2612063507001 ", None).unwrap();

        assert_eq!(kata, KataKunciSantri::Nomor("2612063507001".to_owned()));
    }

    #[test]
    fn nik_diarahkan_ke_web_karena_tidak_ada_di_salinan_lokal() {
        for nik in ["350701200190001", "3507012001900001"] {
            assert_eq!(
                KataKunciSantri::dari(nik, None),
                Err(KataKunciTidakSah::NikHanyaDiWeb)
            );
        }
    }

    #[test]
    fn nama_dengan_tanggal_lahir_dirapikan() {
        let kata = KataKunciSantri::dari("  Ahmad   Fauzi ", Some("2001-01-20")).unwrap();

        let harapan = KataKunciSantri::NamaTanggalLahir {
            nama: "Ahmad Fauzi".to_owned(),
            tanggal_lahir: "2001-01-20".to_owned(),
        };
        assert_eq!(kata, harapan);
    }

    #[test]
    fn nama_tanpa_tanggal_lahir_ditolak() {
        let galat = KataKunciSantri::dari("Ahmad", Some(" ")).unwrap_err();

        assert_eq!(galat.kode(), "tanggal_lahir_wajib_untuk_nama");
    }

    #[test]
    fn nama_satu_huruf_terlalu_pendek() {
        let galat = KataKunciSantri::dari("A", Some("2001-01-20")).unwrap_err();

        assert_eq!(galat.kode(), "kata_kunci_terlalu_pendek");
    }

    #[test]
    fn tanggal_lahir_bukan_format_iso_ditolak() {
        let galat = KataKunciSantri::dari("Ahmad", Some("20-01-2001")).unwrap_err();

        assert_eq!(galat, KataKunciTidakSah::TanggalLahirTidakSah);
    }

    #[test]
    fn debug_tidak_menampilkan_nama() {
        let kata = KataKunciSantri::dari("Ahmad", Some("2001-01-20")).unwrap();

        assert!(!format!("{kata:?}").contains("Ahmad"));
    }
}
