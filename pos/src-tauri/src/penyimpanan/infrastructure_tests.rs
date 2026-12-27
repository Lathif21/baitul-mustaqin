use rusqlite::Connection;

use super::*;

fn database_baru() -> Connection {
    siapkan(Connection::open_in_memory().unwrap()).unwrap()
}

fn isi_master(koneksi: &Connection) {
    koneksi
        .execute_batch(
            "INSERT INTO santri_ringkas (id, nomor_santri, nama, jenis_kelamin, status_nik)
             VALUES ('s1', '2612063507001', 'Santri Uji', 'L', 'belum_diisi');
             INSERT INTO kamar (id, nomor, jenis_kelamin) VALUES ('k1', 'A-01', 'L');",
        )
        .unwrap();
}

mod migrasi {
    use super::*;

    fn versi_terakhir() -> u32 {
        u32::try_from(MIGRASI.len()).unwrap()
    }

    #[test]
    fn database_baru_mendapat_versi_skema_terakhir() {
        assert_eq!(versi_skema(&database_baru()).unwrap(), versi_terakhir());
    }

    #[test]
    fn migrasi_tidak_dijalankan_dua_kali() {
        let koneksi = siapkan(database_baru()).unwrap();

        assert_eq!(versi_skema(&koneksi).unwrap(), versi_terakhir());
    }

    #[test]
    fn database_dari_aplikasi_lebih_baru_ditolak() {
        let koneksi = Connection::open_in_memory().unwrap();
        koneksi.pragma_update(None, "user_version", 99).unwrap();

        let hasil = siapkan(koneksi);

        assert!(matches!(hasil, Err(GalatPenyimpanan::SkemaLebihBaru(99))));
    }

    #[test]
    fn foreign_key_aktif_di_setiap_koneksi() {
        let koneksi = database_baru();

        let aktif: bool = koneksi
            .pragma_query_value(None, "foreign_keys", |b| b.get(0))
            .unwrap();

        assert!(aktif);
    }
}

mod integritas {
    use super::*;

    #[test]
    fn satu_kedatangan_aktif_per_santri() {
        let koneksi = database_baru();
        isi_master(&koneksi);
        let tambah = |id: &str, izin: &str| {
            koneksi.execute(
                "INSERT INTO kedatangan_aktif (id, santri_id, izin_id, kamar_id, waktu_masuk)
                 VALUES (?1, 's1', ?2, 'k1', '2026-12-27T02:00:00Z')",
                (id, izin),
            )
        };

        tambah("d1", "i1").unwrap();

        assert!(tambah("d2", "i2").is_err());
    }

    #[test]
    fn kedatangan_untuk_santri_yang_tidak_ada_ditolak() {
        let koneksi = database_baru();
        isi_master(&koneksi);

        let hasil = koneksi.execute(
            "INSERT INTO kedatangan_aktif (id, santri_id, izin_id, kamar_id, waktu_masuk)
             VALUES ('d1', 'tidak-ada', 'i1', 'k1', '2026-12-27T02:00:00Z')",
            [],
        );

        assert!(hasil.is_err());
    }

    #[test]
    fn isi_antrean_aksi_harus_json() {
        let koneksi = database_baru();

        let hasil = koneksi.execute(
            "INSERT INTO antrean_aksi (id, jenis, terjadi_at, pengguna_id, isi)
             VALUES ('a1', 'scan_masuk', '2026-12-27T02:00:00Z', 'p1', 'bukan json')",
            [],
        );

        assert!(hasil.is_err());
    }
}
