use super::*;

/// Waktu ISO 8601 dengan offset, misalnya `2026-11-05T22:00:00+07:00`.
fn waktu(teks: &str) -> SystemTime {
    let detik = teks.parse::<jiff::Timestamp>().unwrap().as_second();
    SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(u64::try_from(detik).unwrap())
}

/// Masuk Kamis 5 November 2026 pukul 22.00 WIB: 6 minggu jatuh pada 17 Desember 2026.
const MASUK: &str = "2026-11-05T22:00:00+07:00";

mod ked_05_peringatan_enam_minggu {
    use super::*;

    fn peringatan_pada(sekarang: &str) -> Option<PeringatanEnamMinggu> {
        peringatan_enam_minggu(waktu(MASUK), waktu(sekarang))
    }

    #[test]
    fn belum_ada_peringatan_dua_hari_sebelum_enam_minggu() {
        assert_eq!(peringatan_pada("2026-12-15T23:59:00+07:00"), None);
    }

    #[test]
    fn memperingatkan_besok_sehari_sebelum_enam_minggu() {
        assert_eq!(
            peringatan_pada("2026-12-16T00:00:00+07:00"),
            Some(PeringatanEnamMinggu::Besok)
        );
    }

    #[test]
    fn hari_h_dihitung_per_tanggal_wib_bukan_jam_masuk() {
        assert_eq!(
            peringatan_pada("2026-12-17T07:00:00+07:00"),
            Some(PeringatanEnamMinggu::SudahEnamMinggu { lewat_hari: 0 })
        );
    }

    #[test]
    fn menghitung_hari_yang_terlewat() {
        assert_eq!(
            peringatan_pada("2026-12-20T09:00:00+07:00"),
            Some(PeringatanEnamMinggu::SudahEnamMinggu { lewat_hari: 3 })
        );
    }

    #[test]
    fn tanggal_masuk_memakai_tanggal_wib() {
        // 5 November 23.30 UTC = 6 November 06.30 WIB, jadi 6 minggu jatuh pada 18 Desember.
        let masuk = waktu("2026-11-05T23:30:00+00:00");
        let sekarang = waktu("2026-12-17T10:00:00+07:00");

        let peringatan = peringatan_enam_minggu(masuk, sekarang);

        assert_eq!(peringatan, Some(PeringatanEnamMinggu::Besok));
    }
}
