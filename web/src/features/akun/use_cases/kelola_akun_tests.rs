use std::time::{Duration, SystemTime};

use super::*;
use crate::features::akun::domain::{AkunBaru, Role, Username};
use crate::features::akun::memori::RepositoriPenggunaMemori;
use crate::features::log::memori::PencatatMemori;

#[derive(Default)]
struct Uji {
    pengguna: RepositoriPenggunaMemori,
    log: PencatatMemori,
}

impl Uji {
    async fn akun(&self, username: &str, role: Role) -> String {
        let akun = AkunBaru {
            username: Username::dari(username).unwrap(),
            nama_tampilan: username.to_owned(),
            role,
        };
        let password = PasswordBaru::dari("password-sintetis").unwrap();
        (&self.pengguna).buat(&akun, &password).await.unwrap()
    }

    fn oleh(&self, pelaku_id: &str) -> UbahAkun<&RepositoriPenggunaMemori, &PencatatMemori> {
        UbahAkun::new(&self.pengguna, &self.log, konteks(pelaku_id))
    }
}

fn konteks(pelaku_id: &str) -> KonteksAksi {
    let waktu = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
    KonteksAksi::web(waktu, Some(pelaku_id.to_owned()))
}

fn dpd() -> Role {
    Role::Dpd {
        dpd_id: "dpd-1".to_owned(),
    }
}

#[tokio::test]
async fn auth_02_menonaktifkan_lalu_mengaktifkan_akun_dpd() {
    let uji = Uji::default();
    let admin = uji.akun("admin", Role::Admin).await;
    let dpd = uji.akun("dpd-malang", dpd()).await;

    uji.oleh(&admin).nonaktifkan(&dpd).await.unwrap();
    assert!(!uji.pengguna.is_aktif(&dpd));

    uji.oleh(&admin).aktifkan(&dpd).await.unwrap();
    assert!(uji.pengguna.is_aktif(&dpd));
}

#[tokio::test]
async fn auth_02_admin_tidak_bisa_menonaktifkan_dirinya_sendiri() {
    let uji = Uji::default();
    let admin = uji.akun("admin", Role::Admin).await;

    let hasil = uji.oleh(&admin).nonaktifkan(&admin).await;

    assert_eq!(hasil.unwrap_err().kode(), "nonaktifkan_diri_sendiri");
    assert!(uji.log.semua().is_empty());
}

#[tokio::test]
async fn auth_02_admin_aktif_terakhir_tidak_bisa_dinonaktifkan() {
    let uji = Uji::default();
    let admin = uji.akun("admin", Role::Admin).await;
    let kedua = uji.akun("admin-2", Role::Admin).await;
    uji.oleh(&admin).nonaktifkan(&kedua).await.unwrap();

    let hasil = uji.oleh("akun-lain").nonaktifkan(&admin).await;

    assert_eq!(hasil.unwrap_err().kode(), "admin_aktif_terakhir");
}

#[tokio::test]
async fn auth_02_mereset_password_akun() {
    let uji = Uji::default();
    let admin = uji.akun("admin", Role::Admin).await;
    let dpd = uji.akun("dpd-malang", dpd()).await;
    let baru = PasswordBaru::dari("password-baru-1").unwrap();

    uji.oleh(&admin).reset_password(&dpd, &baru).await.unwrap();

    assert_eq!(uji.pengguna.password(&dpd), "password-baru-1");
}

#[tokio::test]
async fn auth_02_menolak_akun_yang_tidak_ada() {
    let uji = Uji::default();

    let hasil = uji.oleh("admin").aktifkan("tidak-ada").await;

    assert_eq!(hasil.unwrap_err().kode(), "akun_tidak_ditemukan");
    assert!(uji.log.semua().is_empty());
}

#[tokio::test]
async fn auth_02_menemukan_ringkasan_akun() {
    let uji = Uji::default();
    let dpd = uji.akun("dpd-malang", dpd()).await;

    let akun = KelolaAkun::new(&uji.pengguna).temukan(&dpd).await.unwrap();

    assert_eq!(akun.username, "dpd-malang");
}

mod log_01_perubahan_akun {
    use super::*;

    #[tokio::test]
    async fn mencatat_setiap_perubahan_atas_nama_admin_dengan_entitas_akun() {
        let uji = Uji::default();
        let admin = uji.akun("admin", Role::Admin).await;
        let dpd = uji.akun("dpd-malang", dpd()).await;
        let baru = PasswordBaru::dari("password-baru-1").unwrap();
        let ubah = uji.oleh(&admin);

        ubah.nonaktifkan(&dpd).await.unwrap();
        ubah.aktifkan(&dpd).await.unwrap();
        ubah.reset_password(&dpd, &baru).await.unwrap();

        let aksi = [
            Aksi::AkunDinonaktifkan,
            Aksi::AkunDiaktifkan,
            Aksi::PasswordDireset,
        ];
        let harapan =
            aksi.map(|aksi| EntriLog::baru(&konteks(&admin), aksi, Some(Entitas::pengguna(&dpd))));
        assert_eq!(uji.log.semua(), harapan);
    }
}
