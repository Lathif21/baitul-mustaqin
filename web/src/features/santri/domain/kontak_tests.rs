use super::*;

mod san_01_no_hp {
    use super::*;

    #[test]
    fn menyimpan_nomor_seluler_dalam_bentuk_08() {
        for isian in [
            "0812-3456-7890",
            "+62 812 3456 7890",
            "6281234567890",
            " 081234567890 ",
        ] {
            assert_eq!(
                NoHp::dari(isian).unwrap().nilai(),
                "081234567890",
                "{isian}"
            );
        }
    }

    #[test]
    fn menerima_10_sampai_13_digit() {
        assert!(NoHp::dari("0812345678").is_ok());
        assert!(NoHp::dari("0812345678901").is_ok());
    }

    #[test]
    fn menolak_yang_bukan_nomor_seluler_indonesia() {
        for salah in [
            "081234567",
            "08123456789012",
            "0212345678",
            "+6521234567890",
            "08123abc890",
            "",
        ] {
            assert!(NoHp::dari(salah).is_err(), "{salah}");
        }
    }
}

mod san_01_email {
    use super::*;

    #[test]
    fn menerima_email_biasa_dalam_huruf_kecil() {
        assert_eq!(
            Email::dari(" Santri@Contoh.ID ").unwrap().nilai(),
            "santri@contoh.id"
        );
    }

    #[test]
    fn menolak_email_yang_tidak_lengkap() {
        for salah in [
            "santri",
            "santri@",
            "@contoh.id",
            "santri@contoh",
            "a b@contoh.id",
            "a@@b.id",
        ] {
            assert!(Email::dari(salah).is_err(), "{salah}");
        }
    }
}
