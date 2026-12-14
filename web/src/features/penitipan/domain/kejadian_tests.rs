use super::*;

mod ttp_04_kejadian_penitipan {
    use super::*;

    #[test]
    fn jenis_kejadian_dibaca_dari_kodenya() {
        let semua = ["hilang", "rusak", "tidak_sesuai"].map(JenisKejadian::dari_kode);

        assert_eq!(
            semua,
            [
                Some(JenisKejadian::Hilang),
                Some(JenisKejadian::Rusak),
                Some(JenisKejadian::TidakSesuai),
            ]
        );
        assert_eq!(JenisKejadian::dari_kode("dicuri"), None);
        assert_eq!(JenisKejadian::TidakSesuai.kode(), "tidak_sesuai");
    }

    #[test]
    fn keterangan_disimpan_tanpa_spasi_di_tepi() {
        let keterangan = KeteranganKejadian::baru("  Layar retak. ").unwrap();

        assert_eq!(keterangan.teks(), "Layar retak.");
    }

    #[test]
    fn keterangan_kosong_ditolak() {
        let hasil = KeteranganKejadian::baru(" ");

        assert_eq!(hasil.unwrap_err(), KeteranganTidakSah::Kosong);
    }

    #[test]
    fn keterangan_paling_panjang_500_karakter() {
        let pas = "é".repeat(KETERANGAN_KEJADIAN_MAKS);
        let lebih = "a".repeat(KETERANGAN_KEJADIAN_MAKS + 1);

        assert!(KeteranganKejadian::baru(&pas).is_ok());
        assert_eq!(
            KeteranganKejadian::baru(&lebih).unwrap_err(),
            KeteranganTidakSah::TerlaluPanjang
        );
    }

    #[test]
    fn kode_kesalahan_stabil() {
        assert_eq!(
            KeteranganTidakSah::Kosong.kode(),
            "keterangan_kejadian_kosong"
        );
        assert_eq!(
            KeteranganTidakSah::TerlaluPanjang.kode(),
            "keterangan_kejadian_terlalu_panjang"
        );
    }

    #[test]
    fn debug_tidak_menampilkan_keterangan() {
        let keterangan = KeteranganKejadian::baru("Nama tertulis di sini").unwrap();

        assert!(!format!("{keterangan:?}").contains("Nama"));
    }
}
