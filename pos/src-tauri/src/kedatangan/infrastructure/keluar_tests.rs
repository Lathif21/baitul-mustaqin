use std::collections::BTreeSet;
use std::sync::Mutex;

use jiff::Timestamp;
use rusqlite::Connection;
use serde_json::Value;

use super::PenyimpananKedatanganSqlite;
use crate::kedatangan::domain::{
    CaraAmbil, KeluarSah, PengambilanSah, PenyimpananKeluar, RekamanScanKeluar,
};
use crate::penyimpanan::infrastructure::{GalatPenyimpanan, siapkan};
use crate::tes::selesaikan;

/// Santri `s1` di kamar A-01 sejak 1 Desember dengan satu penitipan berisi dua barang.
fn database() -> Mutex<Connection> {
    let koneksi = siapkan(Connection::open_in_memory().unwrap()).unwrap();
    koneksi
        .execute_batch(
            "INSERT INTO santri_ringkas (id, nama, jenis_kelamin, status_nik)
             VALUES ('s1', 'Santri Uji', 'L', 'valid_lokal');
             INSERT INTO kamar VALUES ('k1', 'A-01', 'L', 1);
             INSERT INTO loker VALUES ('l1', 'PA-001', 'L');
             INSERT INTO jenis_barang VALUES ('j1', 'Ponsel'), ('j2', 'Buku');
             INSERT INTO kedatangan_aktif VALUES ('d1', 's1', 'i1', 'k1', '2026-12-01T01:00:00Z');
             INSERT INTO penitipan_aktif VALUES ('p1', 'd1', 'l1', 'TT-ABCD2345',
                                                 '2026-12-01T01:00:00Z');
             INSERT INTO barang_titipan VALUES ('b1', 'p1', 'j1', 1, 'hitam'),
                                               ('b2', 'p1', 'j2', 3, NULL);",
        )
        .unwrap();
    Mutex::new(koneksi)
}

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn rekaman() -> RekamanScanKeluar {
    RekamanScanKeluar {
        aksi_id: "a1".into(),
        pengguna_id: "admin-1".into(),
        terjadi_at: waktu("2026-12-09T01:02:33Z"),
        waktu_keluar: waktu("2026-12-09T01:02:00Z"),
        kedatangan_id: "d1".into(),
        santri_id: "s1".into(),
        keluar: KeluarSah {
            alasan_keluar_awal: None,
            pengambilan: Some(PengambilanSah {
                penitipan_id: "p1".into(),
                cara: CaraAmbil::TandaTerima,
            }),
        },
    }
}

fn simpan(database: &Mutex<Connection>, r: &RekamanScanKeluar) -> Result<(), GalatPenyimpanan> {
    selesaikan(PenyimpananKedatanganSqlite { database }.simpan_scan_keluar(r))
}

fn kunci(nilai: &Value) -> BTreeSet<String> {
    nilai.as_object().unwrap().keys().cloned().collect()
}

mod ked_02_baca_kedatangan_aktif {
    use super::*;

    #[test]
    fn kedatangan_dibaca_dengan_kamar_loker_dan_barang() {
        let database = database();

        let penyimpanan = PenyimpananKedatanganSqlite {
            database: &database,
        };
        let kedatangan = selesaikan(penyimpanan.kedatangan_aktif("s1"))
            .unwrap()
            .unwrap();

        assert_eq!(kedatangan.kamar_nomor, "A-01");
        assert_eq!(kedatangan.waktu_masuk, waktu("2026-12-01T01:00:00Z"));
        let penitipan = kedatangan.penitipan.unwrap();
        assert_eq!(penitipan.kode_tanda_terima, "TT-ABCD2345");
        assert_eq!(penitipan.loker_kode, "PA-001");
        let jenis: Vec<&str> = penitipan.barang.iter().map(|b| b.jenis.as_str()).collect();
        assert_eq!(jenis, ["Buku", "Ponsel"]);
    }

    #[test]
    fn santri_tanpa_kedatangan_aktif_kosong() {
        let database = database();

        let penyimpanan = PenyimpananKedatanganSqlite {
            database: &database,
        };

        assert_eq!(
            selesaikan(penyimpanan.kedatangan_aktif("s9")).unwrap(),
            None
        );
    }
}

mod off_02_tulis_scan_keluar {
    use super::*;

    #[test]
    fn kedatangan_dan_penitipan_lokal_selesai_dan_aksi_diantrekan() {
        let database = database();

        simpan(&database, &rekaman()).unwrap();

        let koneksi = database.lock().unwrap();
        let hitung = |sql: &str| koneksi.query_row(sql, [], |b| b.get::<_, i64>(0)).unwrap();
        assert_eq!(hitung("SELECT count(*) FROM kedatangan_aktif"), 0);
        assert_eq!(hitung("SELECT count(*) FROM penitipan_aktif"), 0);
        assert_eq!(hitung("SELECT count(*) FROM barang_titipan"), 0);
        let (keluar, santri_id): (String, String) = koneksi
            .query_row(
                "SELECT s.keluar_terakhir_at, a.santri_id FROM santri_ringkas s, antrean_aksi a",
                [],
                |b| Ok((b.get(0)?, b.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            keluar.parse::<Timestamp>().unwrap(),
            waktu("2026-12-09T01:02:00Z")
        );
        assert_eq!(santri_id, "s1");
    }

    #[test]
    fn isi_aksi_sama_bentuknya_dengan_fixture_kontrak() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/aksi/scan_keluar.json"
        ))
        .unwrap();
        let contoh = &fixture["contoh"][1]["aksi"]["isi"];
        let database = database();

        simpan(&database, &rekaman()).unwrap();

        let isi: String = database
            .lock()
            .unwrap()
            .query_row("SELECT isi FROM antrean_aksi", [], |b| b.get(0))
            .unwrap();
        let isi: Value = serde_json::from_str(&isi).unwrap();
        assert_eq!(kunci(&isi), kunci(contoh));
        assert_eq!(kunci(&isi["pengambilan"]), kunci(&contoh["pengambilan"]));
        assert_eq!(isi["pengambilan"]["cara_ambil"], "tanda_terima");
    }

    #[test]
    fn gagal_di_tengah_tidak_menghapus_kedatangan() {
        let database = database();
        database
            .lock()
            .unwrap()
            .execute_batch(
                "INSERT INTO antrean_aksi (id, jenis, terjadi_at, pengguna_id, isi)
                            VALUES ('a1', 'lain', 'x', 'u', '{}')",
            )
            .unwrap();

        assert!(simpan(&database, &rekaman()).is_err());

        let koneksi = database.lock().unwrap();
        let ada: i64 = koneksi
            .query_row("SELECT count(*) FROM kedatangan_aktif", [], |b| b.get(0))
            .unwrap();
        assert_eq!(ada, 1);
    }
}
