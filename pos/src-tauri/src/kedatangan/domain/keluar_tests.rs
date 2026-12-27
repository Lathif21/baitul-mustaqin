use jiff::Timestamp;

use super::*;

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn kedatangan(penitipan: Option<PenitipanLokal>) -> KedatanganAktifLokal {
    KedatanganAktifLokal {
        id: "kedatangan-1".into(),
        santri_id: "santri-1".into(),
        kamar_nomor: "A-01".into(),
        waktu_masuk: waktu("2026-12-01T01:00:00Z"),
        penitipan,
    }
}

fn penitipan() -> PenitipanLokal {
    PenitipanLokal {
        id: "penitipan-1".into(),
        kode_tanda_terima: "TT-ABCD2345".into(),
        loker_kode: "PA-001".into(),
        barang: vec![],
    }
}

fn isian(alasan: Option<&str>, pengambilan: Option<KonfirmasiPengambilan>) -> IsianKeluar {
    IsianKeluar {
        alasan_keluar_awal: alasan.map(str::to_owned),
        pengambilan,
    }
}

fn tanda_terima(kode: &str) -> Option<KonfirmasiPengambilan> {
    Some(KonfirmasiPengambilan::TandaTerima { kode: kode.into() })
}

const SETELAH_SEMINGGU: &str = "2026-12-08T01:00:00Z";
const SEBELUM_SEMINGGU: &str = "2026-12-08T00:59:00Z";

mod ked_02_scan_keluar {
    use super::*;

    #[test]
    fn keluar_setelah_seminggu_tanpa_alasan_diterima_dan_alasan_tidak_dikirim() {
        let hasil = periksa_keluar(
            &kedatangan(None),
            &isian(Some("tidak perlu"), None),
            waktu(SETELAH_SEMINGGU),
        );

        assert_eq!(hasil.unwrap().alasan_keluar_awal, None);
    }

    #[test]
    fn keluar_sebelum_seminggu_wajib_dengan_alasan() {
        let hasil = periksa_keluar(
            &kedatangan(None),
            &isian(Some("   "), None),
            waktu(SEBELUM_SEMINGGU),
        );

        assert_eq!(hasil, Err(PenolakanKeluar::AlasanKeluarAwalWajib));
    }

    #[test]
    fn alasan_keluar_awal_dirapikan_dan_dibatasi_500_karakter() {
        let k = kedatangan(None);
        let sebelum = waktu(SEBELUM_SEMINGGU);

        let rapi = periksa_keluar(&k, &isian(Some("  sakit  "), None), sebelum).unwrap();
        let panjang = "a".repeat(501);
        let ditolak = periksa_keluar(&k, &isian(Some(&panjang), None), sebelum);

        assert_eq!(rapi.alasan_keluar_awal.as_deref(), Some("sakit"));
        assert_eq!(ditolak, Err(PenolakanKeluar::AlasanTerlaluPanjang));
    }

    #[test]
    fn waktu_keluar_tidak_setelah_waktu_masuk_ditolak() {
        let k = kedatangan(None);

        let hasil = periksa_keluar(&k, &isian(Some("x"), None), k.waktu_masuk);

        assert_eq!(hasil, Err(PenolakanKeluar::WaktuKeluarTidakSah));
    }
}

mod ttp_03_pengambilan {
    use super::*;

    fn periksa(pengambilan: Option<KonfirmasiPengambilan>) -> Result<KeluarSah, PenolakanKeluar> {
        let k = kedatangan(Some(penitipan()));
        periksa_keluar(&k, &isian(None, pengambilan), waktu(SETELAH_SEMINGGU))
    }

    #[test]
    fn keluar_ditolak_sebelum_barang_dikonfirmasi_dikembalikan() {
        assert_eq!(periksa(None), Err(PenolakanKeluar::BarangBelumDikembalikan));
    }

    #[test]
    fn tanda_terima_yang_cocok_mengambil_penitipan() {
        let sah = periksa(tanda_terima("ABCD2345")).unwrap();

        let pengambilan = sah.pengambilan.unwrap();
        assert_eq!(pengambilan.penitipan_id, "penitipan-1");
        assert_eq!(pengambilan.cara.kode(), "tanda_terima");
    }

    #[test]
    fn tanda_terima_milik_santri_lain_ditolak() {
        let hasil = periksa(tanda_terima("ZZZZ2345"));

        assert_eq!(hasil, Err(PenolakanKeluar::PenitipanTidakSesuai));
    }

    #[test]
    fn tanda_terima_hilang_dikonfirmasi_dengan_kartu_santri_sendiri() {
        let kartu = |santri_id: &str| {
            Some(KonfirmasiPengambilan::KartuSantri {
                santri_id: santri_id.into(),
            })
        };

        let sah = periksa(kartu("santri-1")).unwrap();

        assert_eq!(sah.pengambilan.unwrap().cara.kode(), "kartu_santri");
        assert_eq!(
            periksa(kartu("santri-2")),
            Err(PenolakanKeluar::PenitipanTidakSesuai)
        );
    }

    #[test]
    fn pengambilan_tanpa_penitipan_aktif_ditolak() {
        let k = kedatangan(None);
        let hasil = periksa_keluar(
            &k,
            &isian(None, tanda_terima("ABCD2345")),
            waktu(SETELAH_SEMINGGU),
        );

        assert_eq!(hasil, Err(PenolakanKeluar::PenitipanTidakSesuai));
    }
}
