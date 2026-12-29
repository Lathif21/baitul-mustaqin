use std::collections::HashMap;
use std::sync::Mutex;

use jiff::Timestamp;

use super::*;
use crate::akun::domain::{Password, RepositoriSesiLokal};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::tes::selesaikan;

/// Server palsu: satu jawaban tetap untuk setiap login.
struct ServerPalsu(Result<AdminServer, PenolakanServer>);

impl ServerMasuk for ServerPalsu {
    async fn masuk(&self, _: &str, _: &Password) -> Result<AdminServer, PenolakanServer> {
        match &self.0 {
            Ok(admin) => Ok(admin.clone()),
            Err(PenolakanServer::KredensialSalah) => Err(PenolakanServer::KredensialSalah),
            Err(PenolakanServer::Terkunci) => Err(PenolakanServer::Terkunci),
            Err(PenolakanServer::TidakTerjangkau) => Err(PenolakanServer::TidakTerjangkau),
            Err(PenolakanServer::Lain(kode)) => Err(PenolakanServer::Lain(kode.clone())),
        }
    }
}

#[derive(Default)]
struct SesiLokalMemori(Mutex<HashMap<String, SesiLokal>>);

impl RepositoriSesiLokal for &SesiLokalMemori {
    async fn baca(&self, username: &str) -> Result<Option<SesiLokal>, GalatPenyimpanan> {
        Ok(self.0.lock().unwrap().get(username).cloned())
    }

    async fn simpan(&self, sesi: &SesiLokal) -> Result<(), GalatPenyimpanan> {
        let mut isi = self.0.lock().unwrap();
        isi.insert(sesi.username.clone(), sesi.clone());
        Ok(())
    }

    async fn hapus_kedaluwarsa(&self, sekarang: Timestamp) -> Result<(), GalatPenyimpanan> {
        self.0
            .lock()
            .unwrap()
            .retain(|_, sesi| sesi.berlaku_sampai > sekarang);
        Ok(())
    }
}

/// Hash palsu yang bisa dibaca: "hash:" + password.
struct HashPalsu;

impl PembuatHash for HashPalsu {
    fn buat(&self, password: &Password) -> Option<String> {
        Some(format!("hash:{}", password.0))
    }

    fn cocok(&self, password: &Password, hash: &str) -> bool {
        hash == format!("hash:{}", password.0)
    }
}

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn admin() -> AdminServer {
    AdminServer {
        pengguna_id: "p1".to_owned(),
        nama_tampilan: "Admin Pos".to_owned(),
    }
}

/// Username, password, dan waktu percobaan.
fn masuk(
    server: Result<AdminServer, PenolakanServer>,
    lokal: &SesiLokalMemori,
    (username, password, sekarang): (&str, &str, &str),
) -> Result<SesiPos, GagalMasukPos> {
    let masuk = MasukPos::new(ServerPalsu(server), lokal, HashPalsu);
    let percobaan = PercobaanMasuk::baru(username, password.to_owned(), waktu(sekarang));
    selesaikan(masuk.jalankan(&percobaan))
}

const SATU: &str = "2026-12-13T01:00:00Z";
const DUA: &str = "2026-12-13T02:00:00Z";

mod auth_06_login_online {
    use super::*;

    #[test]
    fn admin_diterima_server_dan_salinan_offline_disimpan_tujuh_hari() {
        let lokal = SesiLokalMemori::default();

        let sesi = masuk(Ok(admin()), &lokal, ("Admin.Pos", "rahasia", SATU)).unwrap();

        assert_eq!((sesi.pengguna_id.as_str(), sesi.is_offline), ("p1", false));
        assert_eq!(sesi.berakhir_at, waktu("2026-12-13T13:00:00Z"));
        let salinan = lokal.0.lock().unwrap()["admin.pos"].clone();
        assert_eq!(salinan.berlaku_sampai, waktu("2026-12-20T01:00:00Z"));
        assert_eq!(salinan.hash, "hash:rahasia");
    }

    #[test]
    fn penolakan_server_tidak_mencoba_login_offline() {
        let lokal = SesiLokalMemori::default();
        masuk(Ok(admin()), &lokal, ("admin.pos", "rahasia", SATU)).unwrap();

        let ditolak = Err(PenolakanServer::KredensialSalah);
        let hasil = masuk(ditolak, &lokal, ("admin.pos", "rahasia", DUA));

        assert!(matches!(hasil, Err(GagalMasukPos::KredensialSalah)));
    }
}

mod op_13_login_offline {
    use super::*;

    const PUTUS: Result<AdminServer, PenolakanServer> = Err(PenolakanServer::TidakTerjangkau);

    fn sudah_pernah_online() -> SesiLokalMemori {
        let lokal = SesiLokalMemori::default();
        masuk(Ok(admin()), &lokal, ("admin.pos", "rahasia", SATU)).unwrap();
        lokal
    }

    #[test]
    fn diterima_dengan_password_yang_sama_dalam_tujuh_hari() {
        let lokal = sudah_pernah_online();

        let sesi = masuk(
            PUTUS,
            &lokal,
            ("admin.pos", "rahasia", "2026-12-19T23:00:00Z"),
        );

        assert!(sesi.unwrap().is_offline);
    }

    #[test]
    fn ditolak_setelah_tujuh_hari() {
        let lokal = sudah_pernah_online();

        let hasil = masuk(
            PUTUS,
            &lokal,
            ("admin.pos", "rahasia", "2026-12-20T01:00:00Z"),
        );

        assert!(matches!(hasil, Err(GagalMasukPos::BelumBisaOffline)));
    }

    #[test]
    fn akun_yang_belum_pernah_online_ditolak() {
        let lokal = SesiLokalMemori::default();

        let hasil = masuk(PUTUS, &lokal, ("admin.lain", "rahasia", DUA));

        assert!(matches!(hasil, Err(GagalMasukPos::BelumBisaOffline)));
    }

    #[test]
    fn terkunci_setelah_lima_password_salah() {
        let lokal = sudah_pernah_online();
        for _ in 0..4 {
            let hasil = masuk(PUTUS, &lokal, ("admin.pos", "keliru", DUA));
            assert!(matches!(hasil, Err(GagalMasukPos::KredensialSalah)));
        }

        let kelima = masuk(PUTUS, &lokal, ("admin.pos", "keliru", DUA));
        let benar = masuk(
            PUTUS,
            &lokal,
            ("admin.pos", "rahasia", "2026-12-13T02:10:00Z"),
        );

        assert!(matches!(kelima, Err(GagalMasukPos::Terkunci)));
        assert!(matches!(benar, Err(GagalMasukPos::Terkunci)));
    }
}

mod priv_retensi_sesi_lokal {
    use super::*;

    #[test]
    fn salinan_yang_lewat_tujuh_hari_dihapus_saat_ada_yang_masuk() {
        let lokal = SesiLokalMemori::default();
        masuk(Ok(admin()), &lokal, ("admin.pos", "rahasia", SATU)).unwrap();
        let lain = AdminServer {
            pengguna_id: "p2".to_owned(),
            nama_tampilan: "Admin Lain".to_owned(),
        };

        let delapan_hari = "2026-12-21T01:00:00Z";
        masuk(Ok(lain), &lokal, ("admin.lain", "rahasia", delapan_hari)).unwrap();

        let isi = lokal.0.lock().unwrap();
        assert!(!isi.contains_key("admin.pos"));
        assert!(isi.contains_key("admin.lain"));
    }
}
