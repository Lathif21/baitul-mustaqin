use super::*;

mod off_02_catatan_tinjau {
    use super::*;

    #[test]
    fn catatan_disimpan_tanpa_spasi_di_tepi() {
        let catatan = CatatanTinjau::baru("  Sudah dicek dengan petugas pos. ").unwrap();

        assert_eq!(catatan.teks(), "Sudah dicek dengan petugas pos.");
    }

    #[test]
    fn catatan_kosong_ditolak() {
        let hasil = CatatanTinjau::baru("   ");

        assert_eq!(hasil.unwrap_err(), CatatanTidakSah::Kosong);
    }

    #[test]
    fn catatan_paling_panjang_500_karakter() {
        let pas = "é".repeat(CATATAN_TINJAU_MAKS);
        let lebih = "a".repeat(CATATAN_TINJAU_MAKS + 1);

        assert!(CatatanTinjau::baru(&pas).is_ok());
        assert_eq!(
            CatatanTinjau::baru(&lebih).unwrap_err(),
            CatatanTidakSah::TerlaluPanjang
        );
    }

    #[test]
    fn kode_kesalahan_stabil() {
        assert_eq!(CatatanTidakSah::Kosong.kode(), "catatan_tinjau_kosong");
        assert_eq!(
            CatatanTidakSah::TerlaluPanjang.kode(),
            "catatan_tinjau_terlalu_panjang"
        );
    }
}
