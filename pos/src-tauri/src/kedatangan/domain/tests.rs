use super::*;

fn loker() -> Vec<LokerLokal> {
    vec![LokerLokal {
        id: "l1".into(),
        kode: "PA-001".into(),
        penitipan_aktif: 0,
    }]
}

fn jenis() -> Vec<JenisBarang> {
    vec![JenisBarang {
        id: "j1".into(),
        nama: "Ponsel".into(),
    }]
}

fn barang(jenis_barang_id: &str, jumlah: u32, keterangan: Option<&str>) -> BarangDititipkan {
    BarangDititipkan {
        jenis_barang_id: jenis_barang_id.into(),
        jumlah,
        keterangan: keterangan.map(str::to_owned),
    }
}

fn periksa(
    loker_id: &str,
    daftar: Vec<BarangDititipkan>,
) -> Result<Vec<BarangDititipkan>, PenolakanMasuk> {
    let permintaan = PermintaanPenitipan {
        loker_id: loker_id.into(),
        barang: daftar,
    };
    periksa_penitipan(&permintaan, &loker(), &jenis())
}

mod ttp_01_isian_penitipan {
    use super::*;

    #[test]
    fn keterangan_dirapikan_dan_yang_kosong_menjadi_tanpa_keterangan() {
        let hasil = periksa(
            "l1",
            vec![
                barang("j1", 1, Some("  hitam ")),
                barang("j1", 2, Some(" ")),
            ],
        );

        assert_eq!(
            hasil.unwrap(),
            [barang("j1", 1, Some("hitam")), barang("j1", 2, None)]
        );
    }

    #[test]
    fn loker_yang_bukan_sejenis_ditolak() {
        assert_eq!(
            periksa("l9", vec![barang("j1", 1, None)]),
            Err(PenolakanMasuk::LokerTidakSesuai)
        );
    }

    #[test]
    fn penitipan_tanpa_barang_ditolak() {
        assert_eq!(periksa("l1", Vec::new()), Err(PenolakanMasuk::BarangKosong));
    }

    #[test]
    fn jenis_barang_yang_tidak_dikenal_ditolak() {
        let hasil = periksa("l1", vec![barang("j9", 1, None)]);

        assert_eq!(hasil, Err(PenolakanMasuk::JenisBarangTidakDitemukan));
    }

    #[test]
    fn jumlah_nol_ditolak() {
        assert_eq!(
            periksa("l1", vec![barang("j1", 0, None)]),
            Err(PenolakanMasuk::JumlahTidakSah)
        );
    }

    #[test]
    fn keterangan_500_karakter_diterima_lebih_dari_itu_ditolak() {
        let pas = "é".repeat(PANJANG_KETERANGAN_MAKS);
        let lebih = "a".repeat(PANJANG_KETERANGAN_MAKS + 1);

        assert!(periksa("l1", vec![barang("j1", 1, Some(&pas))]).is_ok());
        let hasil = periksa("l1", vec![barang("j1", 1, Some(&lebih))]);
        assert_eq!(hasil, Err(PenolakanMasuk::KeteranganTerlaluPanjang));
    }
}

mod ttp_02_kode_tanda_terima {
    use super::*;

    #[test]
    fn berawalan_tt_dan_delapan_huruf_yang_tidak_mudah_tertukar() {
        let kode = kode_tanda_terima(u64::MAX);

        let isi = kode.strip_prefix("TT-").unwrap();
        assert_eq!(isi.len(), 8);
        assert!(isi.chars().all(|huruf| !"01OIL".contains(huruf)));
    }

    #[test]
    fn bilangan_acak_berbeda_memberi_kode_berbeda() {
        assert_ne!(kode_tanda_terima(1), kode_tanda_terima(2));
    }

    #[test]
    fn dikenali_aturan_bersama_sebagai_tanda_terima() {
        let kode = kode_tanda_terima(123_456_789);

        let dikenali = aturan::isi_qr::bedakan_isi_qr(&kode);
        assert!(matches!(dikenali, aturan::isi_qr::IsiQr::TandaTerima(_)));
    }
}

mod ked_01_kode_penolakan {
    use super::*;

    #[test]
    fn penolakan_aturan_memakai_kode_yang_sama_dengan_server() {
        let penolakan = PenolakanMasuk::Aturan(aturan::scan_masuk::PenolakanScanMasuk::TanpaIzin);

        assert_eq!(penolakan.kode(), "tanpa_izin");
    }
}
