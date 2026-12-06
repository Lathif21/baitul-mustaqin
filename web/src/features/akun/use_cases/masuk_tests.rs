use std::time::Duration;

use super::*;
use crate::features::akun::memori::{AkunUji, KredensialMemori, RepositoriKunciMemori};
use crate::features::log::memori::PencatatMemori;

fn pukul(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
}

fn admin() -> Username {
    Username::dari("admin").unwrap()
}

fn aktif() -> KredensialMemori {
    KredensialMemori::terdaftar(AkunUji::aktif("akun-1"))
}

fn password_salah() -> KredensialMemori {
    KredensialMemori::password_salah(Some("akun-1"))
}

#[derive(Default)]
struct Uji {
    kunci: RepositoriKunciMemori,
    log: PencatatMemori,
}

impl Uji {
    async fn masuk(&self, kredensial: KredensialMemori, detik: u64) -> Result<AkunUji, GagalMasuk> {
        let konteks = KonteksAksi::web(pukul(detik), None);
        Masuk::new(kredensial, &self.kunci, &self.log)
            .jalankan(&admin(), &konteks)
            .await
    }

    async fn gagal_berulang(&self, kali: u32) {
        for _ in 0..kali {
            let _ = self.masuk(password_salah(), 0).await;
        }
    }
}

#[tokio::test]
async fn auth_01_masuk_dengan_password_yang_cocok() {
    let uji = Uji::default();

    let akun = uji.masuk(aktif(), 0).await;

    assert_eq!(akun.unwrap(), AkunUji::aktif("akun-1"));
}

#[tokio::test]
async fn auth_01_menolak_password_salah_dengan_kode_umum() {
    let uji = Uji::default();

    let hasil = uji.masuk(password_salah(), 0).await;

    assert_eq!(hasil.unwrap_err().kode(), "kredensial_salah");
    assert_eq!(uji.kunci.status(&admin()).gagal(), 1);
}

#[tokio::test]
async fn auth_02_menolak_akun_nonaktif_dengan_kode_yang_sama() {
    let uji = Uji::default();
    let nonaktif = KredensialMemori::terdaftar(AkunUji {
        aktif: false,
        ..AkunUji::aktif("akun-1")
    });

    let hasil = uji.masuk(nonaktif, 0).await;

    assert_eq!(hasil.unwrap_err().kode(), "kredensial_salah");
}

#[tokio::test]
async fn auth_01_mengunci_pada_gagal_kelima() {
    let uji = Uji::default();
    uji.gagal_berulang(4).await;

    let hasil = uji.masuk(password_salah(), 0).await;

    assert_eq!(hasil.unwrap_err().kode(), "akun_terkunci");
}

#[tokio::test]
async fn auth_01_menolak_password_benar_selama_terkunci() {
    let uji = Uji::default();
    uji.gagal_berulang(5).await;

    let hasil = uji.masuk(aktif(), 14 * 60).await;

    assert_eq!(hasil.unwrap_err().kode(), "akun_terkunci");
}

#[tokio::test]
async fn auth_01_masuk_lagi_setelah_kunci_berakhir_dan_hitungan_direset() {
    let uji = Uji::default();
    uji.gagal_berulang(5).await;

    let hasil = uji.masuk(aktif(), 15 * 60).await;

    assert!(hasil.is_ok());
    assert_eq!(uji.kunci.status(&admin()), StatusKunci::default());
}

#[tokio::test]
async fn log_01_mencatat_login_berhasil_atas_nama_akunnya() {
    let uji = Uji::default();

    uji.masuk(aktif(), 0).await.unwrap();

    let entri = &uji.log.semua()[0];
    assert_eq!(entri.aksi, Aksi::LoginBerhasil);
    assert_eq!(entri.konteks.pengguna_id.as_deref(), Some("akun-1"));
    assert_eq!(entri.konteks.waktu, pukul(0));
}

#[tokio::test]
async fn log_01_mencatat_login_gagal_dengan_akun_yang_dicoba_dan_alasannya() {
    let uji = Uji::default();

    let _ = uji.masuk(password_salah(), 0).await;

    let entri = &uji.log.semua()[0];
    assert_eq!(entri.aksi, Aksi::LoginGagal);
    assert_eq!(entri.konteks.pengguna_id, None);
    assert_eq!(entri.entitas, Some(Entitas::pengguna("akun-1")));
    assert_eq!(entri.alasan.as_deref(), Some("kredensial_salah"));
}

#[tokio::test]
async fn log_01_login_gagal_untuk_username_yang_tidak_ada_tanpa_entitas() {
    let uji = Uji::default();

    let _ = uji.masuk(KredensialMemori::password_salah(None), 0).await;

    assert_eq!(uji.log.semua()[0].entitas, None);
}
