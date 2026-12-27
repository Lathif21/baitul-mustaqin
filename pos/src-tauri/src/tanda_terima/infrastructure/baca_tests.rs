use std::sync::Mutex;

use rusqlite::Connection;

use super::SumberTandaTerimaSqlite;
use crate::penyimpanan::infrastructure::siapkan;
use crate::tanda_terima::domain::SumberTandaTerima;
use crate::tes::selesaikan;

fn database() -> Mutex<Connection> {
    let koneksi = siapkan(Connection::open_in_memory().unwrap()).unwrap();
    koneksi
        .execute_batch(
            "INSERT INTO santri_ringkas (id, nomor_santri, nama, jenis_kelamin, status_nik)
             VALUES ('s1', '2612063507001', 'Santri Uji', 'L', 'valid_lokal'),
                    ('s2', NULL, 'Santri Dua', 'L', 'valid_lokal');
             INSERT INTO kamar VALUES ('k1', 'A-01', 'L', 1);
             INSERT INTO loker VALUES ('l1', 'PA-001', 'L');
             INSERT INTO jenis_barang VALUES ('j1', 'Ponsel'), ('j2', 'Buku');
             INSERT INTO kedatangan_aktif VALUES ('d1', 's1', 'i1', 'k1', '2026-12-01T01:00:00Z'),
                                                 ('d2', 's2', 'i2', 'k1', '2026-12-01T01:00:00Z');
             INSERT INTO penitipan_aktif VALUES ('p1', 'd1', 'l1', 'TT-ABCD2345',
                                                 '2026-12-01T01:05:00Z');
             INSERT INTO barang_titipan VALUES ('b1', 'p1', 'j1', 1, NULL),
                                               ('b2', 'p1', 'j2', 3, 'tulis');",
        )
        .unwrap();
    Mutex::new(koneksi)
}

mod ttp_02_data_tanda_terima {
    use super::*;

    #[test]
    fn penitipan_aktif_dibaca_dengan_identitas_loker_dan_barang() {
        let database = database();

        let sumber = SumberTandaTerimaSqlite {
            database: &database,
        };
        let data = selesaikan(sumber.tanda_terima("s1")).unwrap().unwrap();

        assert_eq!(data.kode, "TT-ABCD2345");
        assert_eq!(data.nomor_santri.as_deref(), Some("2612063507001"));
        assert_eq!(data.loker_kode, "PA-001");
        assert_eq!(data.dititipkan_at.to_string(), "2026-12-01T01:05:00Z");
        let jenis: Vec<&str> = data.barang.iter().map(|b| b.jenis.as_str()).collect();
        assert_eq!(jenis, ["Buku", "Ponsel"]);
    }

    #[test]
    fn santri_tanpa_penitipan_aktif_tidak_punya_tanda_terima() {
        let database = database();

        let sumber = SumberTandaTerimaSqlite {
            database: &database,
        };

        assert!(selesaikan(sumber.tanda_terima("s2")).unwrap().is_none());
    }
}
