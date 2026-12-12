use super::*;
use crate::features::impor::domain::{BarisLama, calon_nik, normalkan};

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn hari_ini() -> Tanggal {
    tanggal(2026, 12, 12)
}

fn normal(lahir: &str, masuk: Option<Tanggal>) -> BarisNormal {
    let lama = BarisLama {
        nomor_lama: Some("17".to_owned()),
        nama: "Budi Karangan".to_owned(),
        jenis_kelamin: Some("L".to_owned()),
        tanggal_lahir: Some(lahir.to_owned()),
        tanggal_masuk: masuk,
        jenis_identitas: Some("KTP".to_owned()),
        nomor_identitas: Some("3507011203990001".to_owned()),
        ..BarisLama::default()
    };
    normalkan(lama, hari_ini()).unwrap()
}

fn tanda() -> TandaLama {
    TandaLama {
        kode_kabkota: KodeWilayah::dari("3507").unwrap(),
        nik: None,
        nomor: None,
        dpd_pendaftar_id: None,
        kedatangan: KedatanganLama {
            jumlah: Some(3),
            is_perlu_cek: false,
        },
        hari_ini: hari_ini(),
    }
}

mod imp_06_identitas_lama {
    use super::*;

    #[test]
    fn tanpa_nik_nomor_identitas_disimpan_sebagai_identitas_lama() {
        let santri = susun_santri(&normal("12-03-1999", None), &tanda());

        let identitas = santri.identitas_lama.unwrap();
        assert_eq!(identitas.jenis.as_deref(), Some("KTP"));
        assert_eq!(identitas.nomor, "3507011203990001");
        assert!(santri.nik.is_none());
    }

    #[test]
    fn dengan_nik_identitas_lama_kosong() {
        let baris = normal("12-03-1999", None);
        let tanda = TandaLama {
            nik: calon_nik(&baris),
            ..tanda()
        };

        let santri = susun_santri(&baris, &tanda);

        assert!(santri.nik.is_some());
        assert!(santri.identitas_lama.is_none());
    }
}

mod imp_04_santri_dari_baris {
    use super::*;

    #[test]
    fn domisili_berlaku_sejak_tanggal_masuk_pertama() {
        let masuk = tanggal(2020, 1, 5);

        let santri = susun_santri(&normal("12-03-1999", Some(masuk)), &tanda());

        assert_eq!(santri.domisili.berlaku_sejak, masuk);
        assert_eq!(santri.tanggal_masuk_pertama, Some(masuk));
        assert_eq!(santri.nomor_lama.as_deref(), Some("17"));
    }

    #[test]
    fn tanpa_tanggal_masuk_domisili_berlaku_sejak_hari_impor() {
        let santri = susun_santri(&normal("12-03-1999", None), &tanda());

        assert_eq!(santri.domisili.berlaku_sejak, hari_ini());
    }

    #[test]
    fn tanggal_lahir_hanya_tahun_disimpan_kosong() {
        let santri = susun_santri(&normal("1999", None), &tanda());

        assert_eq!(santri.tanggal_lahir, None);
    }
}
