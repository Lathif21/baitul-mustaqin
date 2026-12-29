use super::*;

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn sesi_lokal() -> SesiLokal {
    SesiLokal {
        pengguna_id: "p1".to_owned(),
        username: "admin.pos".to_owned(),
        nama_tampilan: "Admin Pos".to_owned(),
        hash: "hash".to_owned(),
        berlaku_sampai: waktu("2026-12-20T00:00:00Z"),
        gagal: 0,
        terkunci_sampai: None,
    }
}

mod op_13_login_offline {
    use super::*;

    #[test]
    fn kegagalan_kelima_mengunci_lima_belas_menit() {
        let sekarang = waktu("2026-12-13T01:00:00Z");
        let mut sesi = sesi_lokal();
        for _ in 0..4 {
            sesi = sesi.setelah_gagal(sekarang);
        }
        assert!(!sesi.is_terkunci(sekarang));

        let terkunci = sesi.setelah_gagal(sekarang);

        assert!(terkunci.is_terkunci(waktu("2026-12-13T01:14:59Z")));
        assert!(!terkunci.is_terkunci(waktu("2026-12-13T01:15:00Z")));
        assert_eq!(terkunci.gagal, 0);
    }

    #[test]
    fn berhasil_menghapus_hitungan_gagal() {
        let sekarang = waktu("2026-12-13T01:00:00Z");
        let sesi = sesi_lokal().setelah_gagal(sekarang).setelah_berhasil();

        assert_eq!((sesi.gagal, sesi.terkunci_sampai), (0, None));
    }

    #[test]
    fn sesi_offline_berlaku_dua_belas_jam() {
        let sekarang = waktu("2026-12-13T01:00:00Z");

        let sesi = sesi_lokal().sesi(sekarang);

        assert!(sesi.is_offline);
        assert!(sesi.is_berlaku(waktu("2026-12-13T12:59:59Z")));
        assert!(!sesi.is_berlaku(waktu("2026-12-13T13:00:00Z")));
    }
}

#[test]
fn password_tidak_tampil_di_debug() {
    let teks = format!("{:?}", Password("rahasia-sekali".to_owned()));

    assert!(!teks.contains("rahasia"));
}

#[test]
fn username_dirapikan_tanpa_membedakan_huruf_besar() {
    assert_eq!(rapikan_username("  Admin.Pos "), "admin.pos");
}
