use super::*;

const HARI: Duration = Duration::from_secs(24 * 60 * 60);

fn terbit() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_000_000)
}

mod izn_02_masa_berlaku {
    use super::*;

    #[test]
    fn kedaluwarsa_tiga_puluh_hari_setelah_terbit() {
        assert_eq!(kedaluwarsa_untuk(terbit()), terbit() + 30 * HARI);
    }

    #[test]
    fn izin_aktif_sampai_detik_sebelum_kedaluwarsa() {
        let kedaluwarsa = kedaluwarsa_untuk(terbit());
        let status = |sekarang| StatusIzin::pada(StatusTersimpan::Aktif, kedaluwarsa, sekarang);

        assert_eq!(
            status(kedaluwarsa - Duration::from_secs(1)),
            StatusIzin::Aktif
        );
        assert_eq!(status(kedaluwarsa), StatusIzin::Kedaluwarsa);
    }

    #[test]
    fn izin_dipakai_atau_dibatalkan_tidak_menjadi_kedaluwarsa() {
        let kedaluwarsa = kedaluwarsa_untuk(terbit());
        let nanti = kedaluwarsa + HARI;

        let dipakai = StatusIzin::pada(StatusTersimpan::Dipakai, kedaluwarsa, nanti);
        let batal = StatusIzin::pada(StatusTersimpan::Dibatalkan, kedaluwarsa, nanti);

        assert_eq!(
            (dipakai, batal),
            (StatusIzin::Dipakai, StatusIzin::Dibatalkan)
        );
    }
}

mod izn_03_kode_status {
    use super::*;

    #[test]
    fn setiap_status_punya_kode_yang_bisa_dibaca_kembali() {
        for status in StatusIzin::SEMUA {
            assert_eq!(StatusIzin::dari_kode(status.kode()), Some(status));
        }
        assert_eq!(StatusIzin::dari_kode("lain"), None);
    }
}
