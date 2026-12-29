use super::*;

mod imp_07_kunci_baris_sama {
    use super::*;

    #[test]
    fn nama_dan_nomor_lama_dirapikan() {
        let kunci = KunciSantriLama::dari(Some(" 17 "), "  Ahmad   KARANGAN ", None);

        assert_eq!(kunci.nomor_lama.as_deref(), Some("17"));
        assert_eq!(kunci.nama, "ahmad karangan");
    }

    #[test]
    fn nomor_lama_kosong_dianggap_tidak_ada() {
        let kunci = KunciSantriLama::dari(Some("  "), "Ahmad", None);

        assert_eq!(kunci.nomor_lama, None);
    }

    #[test]
    fn penulisan_berbeda_menghasilkan_kunci_sama() {
        let lahir = Tanggal::dari(1999, 3, 12).ok();

        let a = KunciSantriLama::dari(Some("17"), "Ahmad Karangan", lahir);
        let b = KunciSantriLama::dari(Some("17 "), "AHMAD  karangan", lahir);

        assert_eq!(a, b);
    }
}
