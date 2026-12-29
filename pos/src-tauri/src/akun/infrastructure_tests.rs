use std::sync::Mutex;

use rusqlite::Connection;

use super::*;
use crate::penyimpanan::infrastructure::siapkan;
use crate::tes::selesaikan;

fn database() -> Mutex<Connection> {
    Mutex::new(siapkan(Connection::open_in_memory().unwrap()).unwrap())
}

fn sesi(pengguna_id: &str, username: &str) -> SesiLokal {
    SesiLokal {
        pengguna_id: pengguna_id.to_owned(),
        username: username.to_owned(),
        nama_tampilan: "Admin Pos".to_owned(),
        hash: "$argon2id$contoh".to_owned(),
        berlaku_sampai: "2026-12-20T01:00:00Z".parse().unwrap(),
        gagal: 2,
        terkunci_sampai: Some("2026-12-13T01:15:00Z".parse().unwrap()),
    }
}

mod op_13_sesi_lokal {
    use super::*;

    #[test]
    fn disimpan_lalu_dibaca_utuh() {
        let database = database();
        let repositori = RepositoriSesiLokalSqlite {
            database: &database,
        };

        selesaikan(repositori.simpan(&sesi("p1", "admin.pos"))).unwrap();
        let dibaca = selesaikan(repositori.baca("admin.pos")).unwrap();

        assert_eq!(dibaca, Some(sesi("p1", "admin.pos")));
    }

    #[test]
    fn username_yang_dipakai_akun_lain_menggantikan_baris_lama() {
        let database = database();
        let repositori = RepositoriSesiLokalSqlite {
            database: &database,
        };
        selesaikan(repositori.simpan(&sesi("p1", "admin.pos"))).unwrap();

        selesaikan(repositori.simpan(&sesi("p2", "admin.pos"))).unwrap();

        let dibaca = selesaikan(repositori.baca("admin.pos")).unwrap().unwrap();
        assert_eq!(dibaca.pengguna_id, "p2");
    }

    #[test]
    fn salinan_kedaluwarsa_dihapus_dan_yang_berlaku_tetap() {
        let database = database();
        let repositori = RepositoriSesiLokalSqlite {
            database: &database,
        };
        selesaikan(repositori.simpan(&sesi("p1", "admin.pos"))).unwrap();
        let mut baru = sesi("p2", "admin.lain");
        baru.berlaku_sampai = "2026-12-27T01:00:00Z".parse().unwrap();
        selesaikan(repositori.simpan(&baru)).unwrap();

        let sekarang = "2026-12-20T01:00:00Z".parse().unwrap();
        selesaikan(repositori.hapus_kedaluwarsa(sekarang)).unwrap();

        assert_eq!(selesaikan(repositori.baca("admin.pos")).unwrap(), None);
        assert!(selesaikan(repositori.baca("admin.lain")).unwrap().is_some());
    }
}

#[test]
fn hash_argon2_hanya_cocok_dengan_password_yang_sama() {
    let hash = HashArgon2
        .buat(&Password("password-uji".to_owned()))
        .unwrap();

    assert!(hash.starts_with("$argon2id$"));
    assert!(HashArgon2.cocok(&Password("password-uji".to_owned()), &hash));
    assert!(!HashArgon2.cocok(&Password("password-lain".to_owned()), &hash));
}
