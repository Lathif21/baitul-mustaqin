use super::*;
use crate::bersama::KodeKesalahan;
use crate::features::impor::domain::normalkan;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn hari_ini() -> Tanggal {
    tanggal(2026, 12, 12)
}

/// Baris karangan putra lahir 12-03-1999; isian lain diatur per tes.
fn lama() -> BarisLama {
    BarisLama {
        nama: "Ahmad Karangan".to_owned(),
        jenis_kelamin: Some("L".to_owned()),
        tanggal_lahir: Some("12-03-1999".to_owned()),
        ..BarisLama::default()
    }
}

fn normal(lama: BarisLama) -> BarisNormal {
    normalkan(lama, hari_ini()).unwrap()
}

fn dengan_identitas(jenis: Option<&str>, nomor: &str) -> BarisNormal {
    normal(BarisLama {
        jenis_identitas: jenis.map(str::to_owned),
        nomor_identitas: Some(nomor.to_owned()),
        ..lama()
    })
}

mod imp_06_nik_lama {
    use super::*;

    #[test]
    fn nik_yang_cocok_dengan_data_baris_diambil() {
        let nik = calon_nik(&dengan_identitas(Some("KTP"), "3507011203990001"));

        assert_eq!(
            nik.map(|nik| nik.nilai().to_owned()).as_deref(),
            Some("3507011203990001")
        );
    }

    #[test]
    fn nik_yang_tanggal_lahirnya_tidak_cocok_tidak_diambil() {
        assert!(calon_nik(&dengan_identitas(None, "3507011303990001")).is_none());
    }

    #[test]
    fn nomor_berjenis_selain_nik_atau_ktp_tidak_diambil() {
        assert!(calon_nik(&dengan_identitas(Some("KK"), "3507011203990001")).is_none());
    }

    #[test]
    fn tanggal_lahir_hanya_tahun_tetap_bisa_memakai_nik() {
        let baris = normal(BarisLama {
            tanggal_lahir: Some("1999".to_owned()),
            nomor_identitas: Some("3507011203990001".to_owned()),
            ..lama()
        });

        assert!(calon_nik(&baris).is_some());
    }
}

mod imp_05_jumlah_kedatangan {
    use super::*;

    fn kedatangan(jumlah: Option<u32>, masuk: Option<Tanggal>) -> KedatanganLama {
        let baris = normal(BarisLama {
            jumlah_kedatangan: jumlah,
            tanggal_masuk: masuk,
            ..lama()
        });
        kedatangan_lama(&baris, hari_ini())
    }

    #[test]
    fn kosong_berarti_belum_diisi_dan_tidak_perlu_dicek() {
        let hasil = kedatangan(None, Some(tanggal(2024, 3, 1)));

        assert_eq!(hasil.jumlah, None);
        assert!(!hasil.is_perlu_cek);
    }

    #[test]
    fn di_atas_batas_op_09_ditandai() {
        let masuk = Some(tanggal(2024, 3, 1));

        assert!(!kedatangan(Some(30), masuk).is_perlu_cek);
        assert!(kedatangan(Some(31), masuk).is_perlu_cek);
    }

    #[test]
    fn tanpa_tanggal_masuk_tidak_ada_batas() {
        assert!(!kedatangan(Some(500), None).is_perlu_cek);
    }
}

mod imp_04_perlu_cek_dan_urutan_nomor {
    use super::*;

    fn siap(nomor_lama: Option<&str>, nama: &str, masuk: Tanggal) -> BarisSiap {
        BarisSiap {
            id: nama.to_owned(),
            normal: normal(BarisLama {
                nomor_lama: nomor_lama.map(str::to_owned),
                nama: nama.to_owned(),
                tanggal_masuk: Some(masuk),
                ..lama()
            }),
            kode_kabkota: KodeWilayah::dari("3507").ok(),
        }
    }

    #[test]
    fn alasan_perlu_cek_disebut_semua_dengan_kode_stabil() {
        let kedatangan = KedatanganLama {
            jumlah: Some(99),
            is_perlu_cek: true,
        };

        let alasan = alasan_perlu_cek(false, kedatangan, false);

        let kode: Vec<_> = alasan.iter().map(KodeKesalahan::kode).collect();
        assert_eq!(
            kode,
            [
                "tanpa_nomor_santri",
                "kedatangan_di_atas_batas",
                "nik_perlu_dilengkapi"
            ]
        );
    }

    #[test]
    fn baris_lengkap_tidak_perlu_dicek() {
        let kedatangan = KedatanganLama {
            jumlah: Some(2),
            is_perlu_cek: false,
        };

        assert!(alasan_perlu_cek(true, kedatangan, true).is_empty());
    }

    #[test]
    fn urut_per_tanggal_masuk_lalu_nomor_lama_sebagai_angka_lalu_nama() {
        let masuk = tanggal(2020, 1, 5);
        let mut baris = vec![
            siap(None, "Citra", masuk),
            siap(Some("10"), "Budi", masuk),
            siap(Some("9"), "Eko", masuk),
            siap(Some("10"), "Ahmad", masuk),
            siap(Some("1"), "Dewi", tanggal(2021, 1, 5)),
        ];

        urutkan_untuk_nomor(&mut baris);

        let nama: Vec<_> = baris.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(nama, ["Eko", "Ahmad", "Budi", "Citra", "Dewi"]);
    }
}
