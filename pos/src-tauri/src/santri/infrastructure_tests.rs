use rusqlite::Connection;

use super::*;
use crate::penyimpanan::infrastructure::siapkan;
use crate::tes::selesaikan;

fn database_berisi(santri: &[(&str, Option<&str>, &str, &str)]) -> Mutex<Connection> {
    let koneksi = siapkan(Connection::open_in_memory().unwrap()).unwrap();
    for (id, nomor, nama, tanggal_lahir) in santri {
        koneksi
            .execute(
                "INSERT INTO santri_ringkas (id, nomor_santri, nama, jenis_kelamin, tanggal_lahir,
                     status_nik) VALUES (?1, ?2, ?3, 'L', ?4, 'belum_diisi')",
                params![id, nomor, nama, tanggal_lahir],
            )
            .unwrap();
    }
    Mutex::new(koneksi)
}

fn cari(database: &Mutex<Connection>, kata: &KataKunciSantri, batas: usize) -> Vec<String> {
    let repositori = RepositoriSantriSqlite { database };
    let hasil = selesaikan(repositori.cari(kata, batas)).unwrap();
    hasil.into_iter().map(|santri| santri.id).collect()
}

fn nama_lahir(nama: &str, tanggal_lahir: &str) -> KataKunciSantri {
    KataKunciSantri::NamaTanggalLahir {
        nama: nama.to_owned(),
        tanggal_lahir: tanggal_lahir.to_owned(),
    }
}

mod san_03_cari_offline {
    use super::*;

    #[test]
    fn nomor_santri_dicari_persis() {
        let database = database_berisi(&[
            ("s1", Some("2612063507001"), "Ahmad", "2001-01-20"),
            ("s2", Some("2612063507002"), "Ahmad", "2001-01-20"),
        ]);

        let ditemukan = cari(
            &database,
            &KataKunciSantri::Nomor("2612063507002".into()),
            51,
        );

        assert_eq!(ditemukan, ["s2"]);
    }

    #[test]
    fn sebagian_nama_tanpa_peduli_huruf_besar_dengan_tanggal_lahir_persis() {
        let database = database_berisi(&[
            ("s1", None, "Ahmad Fauzi", "2001-01-20"),
            ("s2", None, "Muhammad Ahmadi", "2001-01-20"),
            ("s3", None, "Ahmad Fauzi", "2001-01-21"),
            ("s4", None, "Budi", "2001-01-20"),
        ]);

        let ditemukan = cari(&database, &nama_lahir("AHMAD", "2001-01-20"), 51);

        assert_eq!(ditemukan, ["s1", "s2"]);
    }

    #[test]
    fn tanda_persen_di_kata_kunci_tidak_menjadi_wildcard() {
        let database = database_berisi(&[("s1", None, "Ahmad", "2001-01-20")]);

        let ditemukan = cari(&database, &nama_lahir("%", "2001-01-20"), 51);

        assert!(ditemukan.is_empty());
    }

    #[test]
    fn hasil_dibatasi_sesuai_permintaan() {
        let database = database_berisi(&[
            ("s1", None, "Ahmad A", "2001-01-20"),
            ("s2", None, "Ahmad B", "2001-01-20"),
            ("s3", None, "Ahmad C", "2001-01-20"),
        ]);

        let ditemukan = cari(&database, &nama_lahir("ahmad", "2001-01-20"), 2);

        assert_eq!(ditemukan, ["s1", "s2"]);
    }
}

mod ttp_02_cetak_ulang {
    use super::*;

    fn titipkan_barang_santri_s1(database: &Mutex<Connection>) {
        database
            .lock()
            .unwrap()
            .execute_batch(
                "INSERT INTO kamar VALUES ('k1', 'A-01', 'L', 1);
                 INSERT INTO loker VALUES ('l1', 'PA-001', 'L');
                 INSERT INTO kedatangan_aktif
                     VALUES ('d1', 's1', 'i1', 'k1', '2026-12-01T01:00:00Z');
                 INSERT INTO penitipan_aktif VALUES ('p1', 'd1', 'l1', 'TT-ABCD2345',
                                                     '2026-12-01T01:00:00Z');",
            )
            .unwrap();
    }

    #[test]
    fn hasil_cari_menandai_santri_dengan_penitipan_aktif() {
        let database = database_berisi(&[
            ("s1", Some("2612063507001"), "Ahmad", "2001-01-20"),
            ("s2", Some("2612063507002"), "Ahmad", "2001-01-20"),
        ]);
        titipkan_barang_santri_s1(&database);

        let repositori = RepositoriSantriSqlite {
            database: &database,
        };
        let hasil = selesaikan(repositori.cari(&nama_lahir("ahmad", "2001-01-20"), 51)).unwrap();

        let tanda: Vec<bool> = hasil.iter().map(|s| s.is_penitipan_aktif).collect();
        assert_eq!(tanda, [true, false]);
    }
}
