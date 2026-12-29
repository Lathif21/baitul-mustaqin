use super::*;

fn bisa_terbit() -> KondisiPenerbitan {
    KondisiPenerbitan {
        is_di_pondok: false,
        is_ada_izin_aktif: false,
        is_nik_valid: true,
        dpd_id: Some("dpd-malang".to_owned()),
    }
}

mod izn_01_penerbitan {
    use super::*;

    #[test]
    fn santri_yang_memenuhi_syarat_mendapat_izin_atas_dpd_domisilinya() {
        assert_eq!(
            periksa_penerbitan(&bisa_terbit()),
            Ok("dpd-malang".to_owned())
        );
    }

    #[test]
    fn menolak_santri_yang_sedang_di_pondok() {
        let kondisi = KondisiPenerbitan {
            is_di_pondok: true,
            ..bisa_terbit()
        };

        assert_eq!(
            periksa_penerbitan(&kondisi),
            Err(IzinDitolak::SantriDiPondok)
        );
    }

    #[test]
    fn menolak_izin_kedua_selama_masih_ada_izin_aktif() {
        let kondisi = KondisiPenerbitan {
            is_ada_izin_aktif: true,
            ..bisa_terbit()
        };

        assert_eq!(
            periksa_penerbitan(&kondisi),
            Err(IzinDitolak::IzinAktifSudahAda)
        );
    }

    #[test]
    fn nik_03_menolak_santri_yang_nik_nya_belum_valid() {
        let kondisi = KondisiPenerbitan {
            is_nik_valid: false,
            ..bisa_terbit()
        };

        assert_eq!(
            periksa_penerbitan(&kondisi),
            Err(IzinDitolak::NikBelumValid)
        );
    }

    #[test]
    fn menolak_bila_dpd_kabkota_domisili_belum_ada() {
        let kondisi = KondisiPenerbitan {
            dpd_id: None,
            ..bisa_terbit()
        };

        assert_eq!(periksa_penerbitan(&kondisi), Err(IzinDitolak::DpdBelumAda));
    }

    #[test]
    fn santri_di_pondok_disebut_lebih_dulu_seperti_urutan_scan_masuk() {
        let kondisi = KondisiPenerbitan {
            is_di_pondok: true,
            is_ada_izin_aktif: true,
            is_nik_valid: false,
            dpd_id: None,
        };

        assert_eq!(
            periksa_penerbitan(&kondisi),
            Err(IzinDitolak::SantriDiPondok)
        );
    }

    #[test]
    fn setiap_penolakan_punya_kode_stabil() {
        let kode = [
            IzinDitolak::SantriDiPondok,
            IzinDitolak::IzinAktifSudahAda,
            IzinDitolak::NikBelumValid,
            IzinDitolak::DpdBelumAda,
        ]
        .map(|galat| galat.kode());

        assert_eq!(
            kode,
            [
                "santri_di_pondok",
                "izin_aktif_sudah_ada",
                "nik_belum_valid",
                "dpd_belum_ada"
            ]
        );
    }
}
