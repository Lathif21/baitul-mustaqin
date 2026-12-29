use super::*;
use crate::bersama::KodeKesalahan;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn hari_ini() -> Tanggal {
    tanggal(2026, 12, 12)
}

fn lahir(teks: &str) -> TanggalLahirLama {
    normalkan_tanggal_lahir(Some(teks), hari_ini())
}

/// Baris karangan dengan jenis kelamin dan identitas yang bisa diatur per tes.
fn baris(jenis_kelamin: Option<&str>, jenis: Option<&str>, nomor: Option<&str>) -> BarisLama {
    BarisLama {
        nama: "Ahmad Karangan".to_owned(),
        jenis_kelamin: jenis_kelamin.map(str::to_owned),
        tanggal_lahir: Some("12-03-1999".to_owned()),
        jenis_identitas: jenis.map(str::to_owned),
        nomor_identitas: nomor.map(str::to_owned),
        ..BarisLama::default()
    }
}

mod imp_02_tanggal_lahir {
    use super::*;

    #[test]
    fn delapan_angka_dibaca_ddmmyyyy_lalu_yyyymmdd() {
        assert_eq!(
            lahir("12031999"),
            TanggalLahirLama::Lengkap(tanggal(1999, 3, 12))
        );
        assert_eq!(
            lahir("19990312"),
            TanggalLahirLama::Lengkap(tanggal(1999, 3, 12))
        );
    }

    #[test]
    fn pemisah_dan_hari_bulan_satu_digit_diterima() {
        let harapan = TanggalLahirLama::Lengkap(tanggal(1999, 3, 2));
        for teks in [
            "02-03-1999",
            "2/3/1999",
            "02.03.1999",
            "1999-03-02",
            " 1999/3/2 ",
        ] {
            assert_eq!(lahir(teks), harapan, "{teks}");
        }
    }

    #[test]
    fn tahun_sebelum_1980_tetap_diterima_sejak_1900() {
        assert_eq!(
            lahir("17081965"),
            TanggalLahirLama::Lengkap(tanggal(1965, 8, 17))
        );
        assert_eq!(lahir("01-01-1899"), TanggalLahirLama::TidakTerbaca);
    }

    #[test]
    fn hanya_tahun_disimpan_sebagai_tahun_saja() {
        assert_eq!(lahir("1999"), TanggalLahirLama::HanyaTahun(1999));
        assert_eq!(lahir("1899"), TanggalLahirLama::TidakTerbaca);
        assert_eq!(lahir("2027"), TanggalLahirLama::TidakTerbaca);
    }

    #[test]
    fn tanggal_tidak_ada_di_kalender_atau_masa_depan_tidak_terbaca() {
        for teks in [
            "31-02-1990",
            "13-12-2026",
            "12-03-99",
            "dua belas maret",
            "1999-3",
        ] {
            assert_eq!(lahir(teks), TanggalLahirLama::TidakTerbaca, "{teks}");
        }
        assert_eq!(
            normalkan_tanggal_lahir(None, hari_ini()),
            TanggalLahirLama::TidakTerbaca
        );
    }

    #[test]
    fn selain_tanggal_lengkap_perlu_dilengkapi() {
        assert!(!TanggalLahirLama::Lengkap(tanggal(1999, 3, 12)).is_perlu_dilengkapi());
        assert!(TanggalLahirLama::HanyaTahun(1999).is_perlu_dilengkapi());
        assert!(TanggalLahirLama::TidakTerbaca.is_perlu_dilengkapi());
    }
}

mod imp_02_jenis_kelamin {
    use super::*;

    fn dari(jenis_kelamin: &str) -> Option<JenisKelamin> {
        normalkan_jenis_kelamin(&baris(Some(jenis_kelamin), None, None))
    }

    #[test]
    fn variasi_putra_menjadi_l() {
        for teks in ["L", "l", "Lk.", "LAKI", "Laki-laki", "laki laki", "PRIA"] {
            assert_eq!(dari(teks), Some(JenisKelamin::L), "{teks}");
        }
    }

    #[test]
    fn variasi_putri_menjadi_p() {
        for teks in ["P", "p", "Pr", "PEREMPUAN", "Wanita", "W"] {
            assert_eq!(dari(teks), Some(JenisKelamin::P), "{teks}");
        }
    }

    #[test]
    fn tidak_dikenal_diambil_dari_nik() {
        let putri = baris(Some("?"), Some("KTP"), Some("3507015203990001"));
        assert_eq!(normalkan_jenis_kelamin(&putri), Some(JenisKelamin::P));
        let tanpa_jenis = baris(None, None, Some("3507011203990001"));
        assert_eq!(normalkan_jenis_kelamin(&tanpa_jenis), Some(JenisKelamin::L));
    }

    #[test]
    fn nomor_kk_atau_bukan_nik_tidak_dipakai() {
        let kk = baris(None, Some("KK"), Some("3507015203990001"));
        assert_eq!(normalkan_jenis_kelamin(&kk), None);
        let pendek = baris(None, Some("NIK"), Some("350701520399"));
        assert_eq!(normalkan_jenis_kelamin(&pendek), None);
    }
}

mod imp_02_normalkan_baris {
    use super::*;

    #[test]
    fn baris_lengkap_dinormalkan() {
        let normal = normalkan(baris(Some("lk"), None, None), hari_ini()).unwrap();
        assert_eq!(normal.jenis_kelamin, JenisKelamin::L);
        assert_eq!(
            normal.tanggal_lahir,
            TanggalLahirLama::Lengkap(tanggal(1999, 3, 12))
        );
        assert_eq!(normal.lama.nama, "Ahmad Karangan");
    }

    #[test]
    fn kunci_kab_kota_disiapkan_untuk_pencocokan() {
        let mut lama = baris(Some("L"), None, None);
        lama.kabkota = Some("Kab.Malang".to_owned());
        let normal = normalkan(lama, hari_ini()).unwrap();
        assert_eq!(normal.kabkota_kunci.as_deref(), Some("KAB MALANG"));
    }

    #[test]
    fn jenis_kelamin_tidak_dikenal_gagal_dengan_kode() {
        let hasil = normalkan(baris(Some("X"), None, None), hari_ini());
        assert_eq!(hasil.err(), Some(AlasanGagal::JenisKelaminTidakDikenal));
        assert_eq!(
            AlasanGagal::JenisKelaminTidakDikenal.kode(),
            "jenis_kelamin_tidak_dikenal"
        );
    }
}
