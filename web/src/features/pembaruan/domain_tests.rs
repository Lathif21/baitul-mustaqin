use super::*;

fn versi(teks: &str) -> VersiPos {
    VersiPos::dari_teks(teks).expect("versi uji sah")
}

mod op_15_versi_pos {
    use super::*;

    #[test]
    fn membaca_mayor_minor_patch() {
        assert_eq!(versi("1.12.3").to_string(), "1.12.3");
    }

    #[test]
    fn menolak_teks_yang_bukan_tiga_angka() {
        for teks in [
            "",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "v1.2.3",
            "1.2.3-beta",
            " 1.2.3",
            "1..3",
        ] {
            assert_eq!(VersiPos::dari_teks(teks), None, "{teks}");
        }
    }

    #[test]
    fn menolak_jalur_folder_dan_nol_di_depan() {
        for teks in ["../1.2.3", "1.2.3/..", "..", "01.2.3", "1.02.3", "1.2.+3"] {
            assert_eq!(VersiPos::dari_teks(teks), None, "{teks}");
        }
    }

    #[test]
    fn membandingkan_per_angka_bukan_per_huruf() {
        assert!(versi("0.10.0") > versi("0.9.9"));
        assert!(versi("1.0.0") > versi("0.99.99"));
    }
}

mod op_15_pilih_pembaruan {
    use super::*;

    #[test]
    fn memilih_versi_tertinggi_yang_lebih_baru() {
        let tersedia = [versi("0.1.1"), versi("0.3.0"), versi("0.2.5")];

        assert_eq!(
            versi_pembaruan(&tersedia, versi("0.1.0")),
            Some(versi("0.3.0"))
        );
    }

    #[test]
    fn tidak_ada_pembaruan_bila_terpasang_sudah_terbaru_atau_lebih_baru() {
        let tersedia = [versi("0.1.0"), versi("0.2.0")];

        assert_eq!(versi_pembaruan(&tersedia, versi("0.2.0")), None);
        assert_eq!(versi_pembaruan(&tersedia, versi("0.3.0")), None);
        assert_eq!(versi_pembaruan(&[], versi("0.1.0")), None);
    }

    #[test]
    fn hanya_windows_64_bit_yang_didukung() {
        assert!(is_platform_didukung("windows", "x86_64"));
        assert!(!is_platform_didukung("windows", "i686"));
        assert!(!is_platform_didukung("linux", "x86_64"));
    }
}
