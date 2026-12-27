use std::sync::Mutex;

use jiff::Timestamp;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::LokalSqlite;
use crate::penyimpanan::infrastructure::siapkan;
use crate::sinkron::domain::{
    DataSantri, HalamanTarik, HasilAksi, HasilKirim, PengaturanPerangkat, Perangkat, TabelTarik,
};
use crate::sinkron::port::{
    PenyimpananAntrean, PenyimpananCatatanFoto, PenyimpananPengaturan, PenyimpananSalinan,
};
use crate::tes::selesaikan;

fn database() -> Mutex<Connection> {
    let koneksi = siapkan(Connection::open_in_memory().unwrap()).unwrap();
    koneksi
        .execute_batch(
            "INSERT INTO santri_ringkas (id, nama, jenis_kelamin, status_nik)
             VALUES ('s1', 'Santri Uji', 'L', 'valid_lokal');
             INSERT INTO kamar VALUES ('k1', 'A-01', 'L', 1);
             INSERT INTO loker VALUES ('l1', 'PA-001', 'L');
             INSERT INTO jenis_barang VALUES ('j1', 'Ponsel');",
        )
        .unwrap();
    Mutex::new(koneksi)
}

fn hitung(database: &Mutex<Connection>, sql: &str) -> i64 {
    database
        .lock()
        .unwrap()
        .query_row(sql, [], |r| r.get(0))
        .unwrap()
}

fn teks(database: &Mutex<Connection>, sql: &str) -> String {
    database
        .lock()
        .unwrap()
        .query_row(sql, [], |r| r.get(0))
        .unwrap()
}

fn terapkan(database: &Mutex<Connection>, tabel: TabelTarik, baris: Vec<Value>) {
    let halaman = HalamanTarik {
        baris,
        cursor: Some("1734055200000000_0193f3a0-0000-7000-8000-000000000001".to_owned()),
        is_selesai: true,
    };
    selesaikan(LokalSqlite { database }.terapkan(tabel, &halaman)).unwrap();
}

fn kedatangan(id: &str, santri_id: &str, waktu_keluar: Value) -> Value {
    json!({ "id": id, "santri_id": santri_id, "izin_id": "i9", "kamar_id": "k1",
            "waktu_masuk": "2026-12-13T08:15:00+07:00", "waktu_keluar": waktu_keluar })
}

mod off_02_antrean {
    use super::*;

    fn antrekan(database: &Mutex<Connection>, id: &str) {
        database
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO antrean_aksi (id, jenis, terjadi_at, pengguna_id, isi, santri_id)
                 VALUES (?1, 'scan_masuk', '2026-12-13T01:15:20Z', 'u1',
                         '{\"santri_id\":\"s1\"}', 's1')",
                [id],
            )
            .unwrap();
    }

    #[test]
    fn antrean_dibaca_berurutan_dan_dibatasi() {
        let database = database();
        for id in ["a1", "a2", "a3"] {
            antrekan(&database, id);
        }
        let lokal = LokalSqlite {
            database: &database,
        };

        let aksi = selesaikan(lokal.antrean(2)).unwrap();

        let id: Vec<_> = aksi.iter().map(|satu| satu.id.as_str()).collect();
        assert_eq!(id, ["a1", "a2"]);
        assert_eq!(aksi[0].isi["santri_id"], "s1");
        assert_eq!(aksi[0].santri_id.as_deref(), Some("s1"));
        assert_eq!(selesaikan(lokal.jumlah_antrean()).unwrap(), 3);
    }

    fn kirim(id: &str, kode: Option<&str>) -> HasilKirim {
        let hasil = kode.map_or(HasilAksi::Diterima, |kode| HasilAksi::Ditolak {
            kode: kode.to_owned(),
        });
        HasilKirim {
            id: id.to_owned(),
            hasil,
        }
    }

    #[test]
    fn diterima_dihapus_dan_ditolak_pindah_ke_perlu_ditinjau() {
        let database = database();
        antrekan(&database, "a1");
        antrekan(&database, "a2");
        let lokal = LokalSqlite {
            database: &database,
        };
        let hasil = [kirim("a1", None), kirim("a2", Some("tanpa_izin"))];
        let sekarang: Timestamp = "2026-12-13T02:00:00Z".parse().unwrap();

        selesaikan(lokal.selesaikan(&hasil, sekarang)).unwrap();

        assert_eq!(hitung(&database, "SELECT count(*) FROM antrean_aksi"), 0);
        let ditinjau = selesaikan(lokal.perlu_ditinjau()).unwrap();
        assert_eq!(ditinjau.len(), 1);
        assert_eq!(
            (ditinjau[0].id.as_str(), ditinjau[0].kode.as_str()),
            ("a2", "tanpa_izin")
        );
        selesaikan(lokal.hapus_tinjauan("a2")).unwrap();
        assert!(selesaikan(lokal.perlu_ditinjau()).unwrap().is_empty());
    }
}

mod off_03_terapkan_tarik {
    use super::*;

    #[test]
    fn santri_diperbarui_dan_santri_yang_dihapus_dibuang() {
        let database = database();
        let baru = json!({ "id": "s2", "nomor_santri": null, "nama": "Santri Dua",
            "jenis_kelamin": "P", "tanggal_lahir": "2010-05-01", "status_nik": "belum_diisi",
            "dihapus": false, "jumlah_kedatangan_sebelumnya": 2, "jumlah_kedatangan_sistem": 1,
            "keluar_terakhir_at": "2026-10-01T10:00:00+07:00" });

        terapkan(
            &database,
            TabelTarik::Santri,
            vec![baru, json!({ "id": "s1", "dihapus": true })],
        );

        assert_eq!(hitung(&database, "SELECT count(*) FROM santri_ringkas"), 1);
        let keluar = teks(&database, "SELECT keluar_terakhir_at FROM santri_ringkas");
        assert_eq!(keluar, "2026-10-01T03:00:00Z");
    }

    #[test]
    fn cursor_tabel_disimpan_bersama_barisnya() {
        let database = database();
        terapkan(&database, TabelTarik::Kamar, vec![]);
        let lokal = LokalSqlite {
            database: &database,
        };

        let cursor = selesaikan(lokal.cursor(TabelTarik::Kamar)).unwrap();

        assert!(cursor.unwrap().starts_with("1734055200000000_"));
        assert_eq!(selesaikan(lokal.cursor(TabelTarik::Loker)).unwrap(), None);
    }

    #[test]
    fn hanya_izin_aktif_yang_disimpan() {
        let database = database();
        let izin = |id: &str, status: &str| {
            json!({ "id": id, "santri_id": "s1", "diterbitkan_at": "2026-12-01T00:00:00Z",
                    "kedaluwarsa_at": "2026-12-31T00:00:00Z", "status": status })
        };

        terapkan(
            &database,
            TabelTarik::Izin,
            vec![izin("i1", "aktif"), izin("i2", "dicabut")],
        );
        terapkan(&database, TabelTarik::Izin, vec![izin("i1", "terpakai")]);

        assert_eq!(hitung(&database, "SELECT count(*) FROM izin_aktif"), 0);
    }

    #[test]
    fn kedatangan_yang_sudah_keluar_dibuang_dan_baris_tanpa_santri_dilewati() {
        let database = database();
        let masuk = kedatangan("d1", "s1", Value::Null);
        let yatim = kedatangan("d2", "s-tidak-ada", Value::Null);

        terapkan(&database, TabelTarik::Kedatangan, vec![masuk, yatim]);
        assert_eq!(
            hitung(&database, "SELECT count(*) FROM kedatangan_aktif"),
            1
        );
        let keluar = kedatangan("d1", "s1", json!("2026-12-14T08:00:00+07:00"));
        terapkan(&database, TabelTarik::Kedatangan, vec![keluar]);

        assert_eq!(
            hitung(&database, "SELECT count(*) FROM kedatangan_aktif"),
            0
        );
        assert_eq!(hitung(&database, "SELECT count(*) FROM status_sinkron"), 1);
    }

    fn masuk(database: &Mutex<Connection>, kedatangan_id: &str) {
        let baris = kedatangan(kedatangan_id, "s1", Value::Null);
        terapkan(database, TabelTarik::Kedatangan, vec![baris]);
    }

    fn penitipan(diambil: Value) -> Value {
        json!({ "id": "p1", "kedatangan_id": "d1", "loker_id": "l1",
            "kode_tanda_terima": "TT-ABCDEFGH", "dititipkan_at": "2026-12-13T08:16:00+07:00",
            "diambil_at": diambil, "barang": [{ "id": "b1", "jenis_barang_id": "j1",
            "jumlah": 1, "keterangan": null }] })
    }

    #[test]
    fn penitipan_disimpan_dengan_barangnya_sampai_diambil() {
        let database = database();
        masuk(&database, "d1");

        terapkan(
            &database,
            TabelTarik::Penitipan,
            vec![penitipan(Value::Null)],
        );
        assert_eq!(hitung(&database, "SELECT count(*) FROM barang_titipan"), 1);
        let diambil = penitipan(json!("2026-12-14T01:00:00Z"));
        terapkan(&database, TabelTarik::Penitipan, vec![diambil]);

        assert_eq!(hitung(&database, "SELECT count(*) FROM penitipan_aktif"), 0);
        assert_eq!(hitung(&database, "SELECT count(*) FROM barang_titipan"), 0);
    }

    fn barang_dengan_jenis_offline(database: &Mutex<Connection>) {
        masuk(database, "d1");
        let sql = "INSERT INTO jenis_barang VALUES ('j-offline', 'HP');
             INSERT INTO penitipan_aktif VALUES ('p1', 'd1', 'l1', 'TT-ABCDEFGH', 'x');
             INSERT INTO barang_titipan VALUES ('b1', 'p1', 'j-offline', 1, NULL);
             INSERT INTO antrean_aksi (id, jenis, terjadi_at, pengguna_id, isi)
             VALUES ('a1', 'scan_masuk', 'x', 'u1',
                     '{\"penitipan\":{\"barang\":[{\"jenis_barang_id\":\"j-offline\"}]}}');";
        database.lock().unwrap().execute_batch(sql).unwrap();
    }

    #[test]
    fn d_92_alias_memindahkan_barang_dan_isi_antrean_ke_jenis_tujuan() {
        let database = database();
        barang_dengan_jenis_offline(&database);

        let alias = json!({ "id": "j-offline", "jenis_barang_id": "j1" });
        terapkan(&database, TabelTarik::JenisBarangAlias, vec![alias]);

        let jenis = teks(&database, "SELECT jenis_barang_id FROM barang_titipan");
        assert_eq!(jenis, "j1");
        assert_eq!(hitung(&database, "SELECT count(*) FROM jenis_barang"), 1);
        let isi = teks(&database, "SELECT isi FROM antrean_aksi");
        assert_eq!(
            isi,
            r#"{"penitipan":{"barang":[{"jenis_barang_id":"j1"}]}}"#
        );
    }

    #[test]
    fn jenis_barang_offline_bernama_sama_digabung_ke_id_server() {
        let database = database();
        let baris = json!({ "id": "j-server", "nama": "ponsel " });

        terapkan(&database, TabelTarik::JenisBarang, vec![baris]);

        assert_eq!(teks(&database, "SELECT id FROM jenis_barang"), "j-server");
    }

    fn data_server() -> DataSantri {
        DataSantri {
            santri: json!({ "id": "s1", "nama": "Santri Uji", "jenis_kelamin": "L",
                            "status_nik": "valid_lokal", "jumlah_kedatangan_sistem": 3 }),
            izin: vec![json!({ "id": "i1", "santri_id": "s1",
                "diterbitkan_at": "2026-12-01T00:00:00Z", "kedaluwarsa_at": "2026-12-31T00:00:00Z",
                "status": "aktif" })],
            kedatangan: Vec::new(),
            penitipan: Vec::new(),
        }
    }

    #[test]
    fn santri_yang_di_scan_diganti_keadaan_server() {
        let database = database();
        masuk(&database, "d-lokal");
        let data = data_server();

        selesaikan(
            LokalSqlite {
                database: &database,
            }
            .ganti_santri(&data),
        )
        .unwrap();

        assert_eq!(
            hitung(&database, "SELECT count(*) FROM kedatangan_aktif"),
            0
        );
        assert_eq!(hitung(&database, "SELECT count(*) FROM izin_aktif"), 1);
        let jumlah = "SELECT jumlah_kedatangan_sistem FROM santri_ringkas";
        assert_eq!(hitung(&database, jumlah), 3);
    }
}

mod priv_06_foto {
    use super::*;

    #[test]
    fn hanya_santri_dengan_izin_aktif_atau_kedatangan_aktif_perlu_foto() {
        let database = database();
        let lokal = LokalSqlite {
            database: &database,
        };
        assert!(selesaikan(lokal.santri_perlu_foto()).unwrap().is_empty());

        terapkan(
            &database,
            TabelTarik::Kedatangan,
            vec![kedatangan("d1", "s1", Value::Null)],
        );

        assert_eq!(selesaikan(lokal.santri_perlu_foto()).unwrap(), ["s1"]);
    }
}

mod d_93_pengaturan {
    use super::*;

    fn pengaturan() -> PengaturanPerangkat {
        PengaturanPerangkat {
            alamat_server: "https://pos.contoh.test".to_owned(),
            perangkat: Perangkat {
                id: "p1".to_owned(),
                nama: "Pos Pusat 1".to_owned(),
            },
            sinkron_terakhir_at: None,
        }
    }

    #[test]
    fn pengaturan_perangkat_disimpan_dan_waktu_sinkron_dicatat() {
        let database = database();
        let lokal = LokalSqlite {
            database: &database,
        };
        let pengaturan = pengaturan();
        let sekarang: Timestamp = "2026-12-13T02:00:00Z".parse().unwrap();

        selesaikan(lokal.simpan_pengaturan(&pengaturan)).unwrap();
        selesaikan(lokal.catat_sinkron(sekarang)).unwrap();

        let tersimpan = selesaikan(lokal.baca_pengaturan()).unwrap().unwrap();
        assert_eq!(tersimpan.perangkat, pengaturan.perangkat);
        assert_eq!(tersimpan.sinkron_terakhir_at, Some(sekarang));
    }
}
