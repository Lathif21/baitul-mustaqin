use std::time::Duration;

use super::*;

/// Waktu ISO 8601 dengan offset, misalnya `2026-11-20T10:00:00+07:00`.
fn waktu(iso: &str) -> SystemTime {
    let detik = iso.parse::<jiff::Timestamp>().unwrap().as_second();
    SystemTime::UNIX_EPOCH + Duration::from_secs(u64::try_from(detik).unwrap())
}

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

/// Aturan jeda itu sendiri diuji lewat `fixtures/aturan/jeda.json`; di sini hanya peringatannya.
mod izn_01_peringatan_jeda {
    use super::*;

    #[test]
    fn tanpa_kedatangan_sebelumnya_tidak_ada_peringatan() {
        assert_eq!(
            peringatan_jeda(None, waktu("2026-12-12T09:00:00+07:00")),
            None
        );
    }

    #[test]
    fn jeda_belum_terpenuhi_memberi_tanggal_paling_awal_boleh_masuk() {
        let keluar = Some(waktu("2026-11-20T10:00:00+07:00"));

        assert_eq!(
            peringatan_jeda(keluar, waktu("2026-12-12T09:00:00+07:00")),
            Some(tanggal(2026, 12, 20))
        );
    }

    #[test]
    fn jeda_terpenuhi_tepat_pada_tanggal_boleh_masuk() {
        let keluar = Some(waktu("2026-11-12T16:00:00+07:00"));

        assert_eq!(
            peringatan_jeda(keluar, waktu("2026-12-12T07:00:00+07:00")),
            None
        );
    }
}
