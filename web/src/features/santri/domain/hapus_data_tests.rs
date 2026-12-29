use super::*;

fn santri() -> SantriUntukHapus {
    SantriUntukHapus {
        is_izin_aktif: false,
        is_kedatangan_aktif: false,
        is_penitipan_aktif: false,
        foto_path: None,
        kunci: KunciSantriLama::dari(None, "Santri Uji", None),
    }
}

mod d_101_hapus_data_pribadi {
    use super::*;

    #[test]
    fn boleh_dihapus_tanpa_izin_kedatangan_dan_penitipan_aktif() {
        assert_eq!(periksa_hapus(&santri()), Ok(()));
    }

    #[test]
    fn ditolak_selama_santri_masih_di_pondok() {
        let di_pondok = SantriUntukHapus {
            is_kedatangan_aktif: true,
            ..santri()
        };
        assert_eq!(
            periksa_hapus(&di_pondok),
            Err(PenghalangHapus::KedatanganAktif)
        );
    }

    #[test]
    fn ditolak_selama_barang_titipan_belum_diambil() {
        let menitip = SantriUntukHapus {
            is_penitipan_aktif: true,
            ..santri()
        };
        assert_eq!(
            periksa_hapus(&menitip),
            Err(PenghalangHapus::PenitipanAktif)
        );
    }

    #[test]
    fn ditolak_selama_izin_masih_aktif() {
        let berizin = SantriUntukHapus {
            is_izin_aktif: true,
            ..santri()
        };
        assert_eq!(periksa_hapus(&berizin), Err(PenghalangHapus::IzinAktif));
    }

    #[test]
    fn kode_penolakan_stabil() {
        assert_eq!(
            PenghalangHapus::KedatanganAktif.kode(),
            "hapus_saat_kedatangan_aktif"
        );
        assert_eq!(
            PenghalangHapus::PenitipanAktif.kode(),
            "hapus_saat_penitipan_aktif"
        );
        assert_eq!(PenghalangHapus::IzinAktif.kode(), "hapus_saat_izin_aktif");
    }
}
