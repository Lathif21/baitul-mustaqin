use std::time::{Duration, SystemTime};

use super::*;

fn penghuni(keluar: Option<SystemTime>) -> PenghuniKamar {
    PenghuniKamar {
        kedatangan_id: "kedatangan-1".to_owned(),
        santri_id: "santri-1".to_owned(),
        nomor_santri: None,
        nama: "Santri Contoh".to_owned(),
        nama_kabkota: "Kabupaten Malang".to_owned(),
        waktu_masuk: SystemTime::UNIX_EPOCH + Duration::from_secs(60),
        waktu_keluar: keluar,
    }
}

mod lap_04_riwayat_kamar {
    use super::*;

    #[test]
    fn satu_baris_per_kedatangan_dengan_keluar_kosong_bila_masih_di_pondok() {
        let buku = buku_riwayat_kamar("A-01", "2026-12-13T08:15", &[penghuni(None)]);

        let lembar = &buku.lembar[0];
        assert_eq!(lembar.nama, "Riwayat Kamar");
        assert_eq!(lembar.kolom.len(), lembar.baris[0].len());
        assert_eq!(lembar.baris[0][1], Sel::Kosong);
        assert_eq!(lembar.baris[0][2], Sel::teks("Santri Contoh"));
        assert_eq!(lembar.baris[0][5], Sel::Kosong);
    }

    #[test]
    fn nama_file_tanpa_karakter_yang_tidak_aman() {
        let buku = buku_riwayat_kamar("A/01 x", "2026-12-01..2026-12-07", &[]);

        assert_eq!(
            buku.nama_file,
            "riwayat-kamar-A_01_x-2026-12-01..2026-12-07.xlsx"
        );
    }
}
