use std::collections::BTreeSet;

use jiff::Timestamp;
use rusqlite::Connection;
use serde_json::Value;

use super::*;
use crate::kedatangan::domain::{BarangDititipkan, JenisBarang, RekamanPenitipan};
use crate::penyimpanan::infrastructure::siapkan;
use crate::tes::selesaikan;

fn database() -> Mutex<Connection> {
    let koneksi = siapkan(Connection::open_in_memory().unwrap()).unwrap();
    koneksi
        .execute_batch(
            "INSERT INTO santri_ringkas (id, nama, jenis_kelamin, status_nik, keluar_terakhir_at)
             VALUES ('s1', 'Santri Uji', 'L', 'valid_lokal', '2026-10-01T03:00:00Z');
             INSERT INTO izin_aktif VALUES ('i1', 's1', '2026-12-20T00:00:00Z',
                                            '2027-01-19T00:00:00+07:00');
             INSERT INTO kamar VALUES ('k1', 'A-01', 'L', 1), ('k2', 'A-02', 'L', 0),
                                      ('k3', 'B-01', 'P', 1);
             INSERT INTO loker VALUES ('l1', 'PA-001', 'L'), ('l2', 'PI-001', 'P');
             INSERT INTO jenis_barang VALUES ('j1', 'Ponsel');",
        )
        .unwrap();
    Mutex::new(koneksi)
}

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn rekaman(penitipan: Option<RekamanPenitipan>) -> RekamanScanMasuk {
    RekamanScanMasuk {
        aksi_id: "a1".into(),
        pengguna_id: "admin-1".into(),
        terjadi_at: waktu("2026-12-27T02:15:42Z"),
        waktu_masuk: waktu("2026-12-27T02:15:00Z"),
        kedatangan_id: "d1".into(),
        santri_id: "s1".into(),
        izin_id: "i1".into(),
        kamar_id: "k1".into(),
        penitipan,
    }
}

fn penitipan() -> RekamanPenitipan {
    let barang = BarangDititipkan {
        jenis_barang_id: "j1".into(),
        jumlah: 1,
        keterangan: None,
    };
    RekamanPenitipan {
        id: "p1".into(),
        loker_id: "l1".into(),
        kode_tanda_terima: "TT-ABCD2345".into(),
        barang: vec![("b1".into(), barang)],
    }
}

fn kunci(nilai: &Value) -> BTreeSet<String> {
    nilai.as_object().unwrap().keys().cloned().collect()
}

mod ked_01_keadaan_lokal {
    use super::*;

    #[test]
    fn keadaan_santri_dibaca_dari_salinan_lokal() {
        let database = database();
        let pos = PenyimpananKedatanganSqlite {
            database: &database,
        };

        let keadaan = selesaikan(pos.keadaan_santri("s1")).unwrap().unwrap();

        assert_eq!(
            keadaan.izin_aktif.unwrap().kedaluwarsa_at,
            waktu("2027-01-18T17:00:00Z")
        );
        assert_eq!(keadaan.keluar_terakhir, Some(waktu("2026-10-01T03:00:00Z")));
        assert!(keadaan.is_nik_valid && !keadaan.is_di_pondok);
    }

    #[test]
    fn hanya_kamar_aktif_sejenis_yang_ditawarkan() {
        let database = database();
        let pos = PenyimpananKedatanganSqlite {
            database: &database,
        };

        let kamar = selesaikan(pos.kamar(JenisKelamin::L)).unwrap();

        assert_eq!(
            kamar,
            [Kamar {
                id: "k1".into(),
                nomor: "A-01".into()
            }]
        );
    }
}

mod off_02_tulis_scan_masuk {
    use super::*;

    fn simpan(database: &Mutex<Connection>, r: RekamanScanMasuk) -> Result<(), GalatPenyimpanan> {
        selesaikan(PenyimpananKedatanganSqlite { database }.simpan_scan_masuk(&r))
    }

    fn isi_antrean(database: &Mutex<Connection>) -> Value {
        let koneksi = database.lock().unwrap();
        let isi: String = koneksi
            .query_row("SELECT isi FROM antrean_aksi", [], |b| b.get(0))
            .unwrap();
        serde_json::from_str(&isi).unwrap()
    }

    #[test]
    fn kedatangan_penitipan_dan_aksi_ditulis_bersama_dan_izin_terpakai() {
        let database = database();

        simpan(&database, rekaman(Some(penitipan()))).unwrap();

        let koneksi = database.lock().unwrap();
        let hitung = |sql: &str| koneksi.query_row(sql, [], |b| b.get::<_, i64>(0)).unwrap();
        assert_eq!(hitung("SELECT count(*) FROM kedatangan_aktif"), 1);
        assert_eq!(hitung("SELECT count(*) FROM barang_titipan"), 1);
        assert_eq!(hitung("SELECT count(*) FROM izin_aktif"), 0);
        assert_eq!(
            hitung("SELECT jumlah_kedatangan_sistem FROM santri_ringkas"),
            1
        );
    }

    #[test]
    fn antrean_mencatat_santri_untuk_ditarik_ulang_bila_ditolak() {
        let database = database();

        simpan(&database, rekaman(None)).unwrap();

        let koneksi = database.lock().unwrap();
        let santri_id: Option<String> = koneksi
            .query_row("SELECT santri_id FROM antrean_aksi", [], |b| b.get(0))
            .unwrap();
        assert_eq!(santri_id, Some(rekaman(None).santri_id));
    }

    #[test]
    fn isi_aksi_sama_bentuknya_dengan_fixture_kontrak() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../../../../fixtures/aksi/scan_masuk.json"))
                .unwrap();
        let contoh = &fixture["contoh"][1]["aksi"]["isi"];
        let database = database();

        simpan(&database, rekaman(Some(penitipan()))).unwrap();

        let isi = isi_antrean(&database);
        assert_eq!(kunci(&isi), kunci(contoh));
        assert_eq!(kunci(&isi["penitipan"]), kunci(&contoh["penitipan"]));
        assert_eq!(
            kunci(&isi["penitipan"]["barang"][0]),
            kunci(&contoh["penitipan"]["barang"][0])
        );
    }

    #[test]
    fn gagal_di_tengah_tidak_meninggalkan_kedatangan_tanpa_aksi() {
        let database = database();
        simpan(&database, rekaman(None)).unwrap();
        let kedua = RekamanScanMasuk {
            kedatangan_id: "d2".into(),
            ..rekaman(None)
        };

        assert!(simpan(&database, kedua).is_err());

        let koneksi = database.lock().unwrap();
        let ada: i64 = koneksi
            .query_row(
                "SELECT count(*) FROM kedatangan_aktif WHERE id = 'd2'",
                [],
                |b| b.get(0),
            )
            .unwrap();
        assert_eq!(ada, 0);
    }

    fn jenis_baru() -> RekamanJenisBarangBaru {
        let jenis = JenisBarang {
            id: "j2".into(),
            nama: "Buku".into(),
        };
        let terjadi_at = waktu("2026-12-27T02:15:00Z");
        RekamanJenisBarangBaru {
            aksi_id: "a2".into(),
            pengguna_id: "a".into(),
            terjadi_at,
            jenis,
        }
    }

    #[test]
    fn jenis_barang_baru_ditulis_dengan_aksinya() {
        let database = database();
        let pos = PenyimpananKedatanganSqlite {
            database: &database,
        };

        selesaikan(pos.simpan_jenis_barang_baru(&jenis_baru())).unwrap();

        let harapan = serde_json::json!({ "jenis_barang_id": "j2", "nama": "Buku" });
        assert_eq!(isi_antrean(&database), harapan);
    }
}

mod ttp_02_kode_dari_uuid {
    use super::*;

    #[test]
    fn kode_tanda_terima_perangkat_berbeda_setiap_kali() {
        assert_ne!(
            PembuatIdUuid.kode_tanda_terima(),
            PembuatIdUuid.kode_tanda_terima()
        );
    }
}
