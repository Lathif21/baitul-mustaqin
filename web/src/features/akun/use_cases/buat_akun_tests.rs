use std::time::{Duration, SystemTime};

use super::*;
use crate::features::akun::memori::RepositoriPenggunaMemori;
use crate::features::dpd::memori::RepositoriDpdMemori;
use crate::features::log::memori::PencatatMemori;
use crate::features::wilayah::domain::Wilayah;
use crate::features::wilayah::memori::RepositoriWilayahMemori;

struct Repositori {
    pengguna: RepositoriPenggunaMemori,
    wilayah: RepositoriWilayahMemori,
    dpd: RepositoriDpdMemori,
    log: PencatatMemori,
}

impl Repositori {
    async fn baru() -> Self {
        let wilayah = RepositoriWilayahMemori::default();
        let data =
            [("35", "Jawa Timur"), ("3507", "Kabupaten Malang")].map(|(kode, nama)| Wilayah {
                kode: KodeWilayah::dari(kode).unwrap(),
                nama: nama.to_owned(),
            });
        (&wilayah).simpan_semua(&data).await.unwrap();
        Self {
            pengguna: RepositoriPenggunaMemori::default(),
            wilayah,
            dpd: RepositoriDpdMemori::default(),
            log: PencatatMemori::default(),
        }
    }

    async fn buat(&self, data: &DataAkunBaru) -> Result<String, GagalBuatAkun> {
        let dpd = BuatDpd::new(&self.wilayah, &self.dpd);
        BuatAkun::new(&self.pengguna, dpd, &self.log)
            .jalankan(data, &konteks())
            .await
    }
}

fn data(username: &str, nama_tampilan: &str, jenis: JenisAkun) -> DataAkunBaru {
    DataAkunBaru {
        username: Username::dari(username).unwrap(),
        nama_tampilan: nama_tampilan.to_owned(),
        jenis,
        password: PasswordBaru::dari("password-sintetis").unwrap(),
    }
}

fn konteks() -> KonteksAksi {
    let waktu = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
    KonteksAksi::web(waktu, Some("admin-pelaku".to_owned()))
}

fn dpd(kode: &str) -> JenisAkun {
    JenisAkun::Dpd {
        kode_kabkota: KodeWilayah::dari(kode).unwrap(),
    }
}

#[tokio::test]
async fn auth_02_membuat_akun_admin_dengan_nama_tanpa_spasi_tepi() {
    let repositori = Repositori::baru().await;

    repositori
        .buat(&data("admin", " Admin Pusat ", JenisAkun::Admin))
        .await
        .unwrap();

    let akun = repositori.pengguna.semua();
    assert_eq!(akun[0].nama_tampilan, "Admin Pusat");
    assert_eq!(akun[0].role, Role::Admin);
}

#[tokio::test]
async fn auth_02_akun_dpd_terhubung_ke_dpd_kabkota_yang_dibuat_bila_belum_ada() {
    let repositori = Repositori::baru().await;

    repositori
        .buat(&data("dpd-malang", "DPD 1", dpd("3507")))
        .await
        .unwrap();
    repositori
        .buat(&data("dpd-malang-2", "DPD 2", dpd("3507")))
        .await
        .unwrap();

    let akun = repositori.pengguna.semua();
    assert_eq!(repositori.dpd.jumlah(), 1);
    assert_eq!(akun[0].role, akun[1].role);
    assert_eq!(akun[0].role.nama(), "dpd");
}

#[tokio::test]
async fn auth_02_menolak_akun_dpd_untuk_wilayah_yang_bukan_kabkota() {
    let repositori = Repositori::baru().await;

    let hasil = repositori.buat(&data("dpd-jatim", "DPD", dpd("35"))).await;

    assert_eq!(hasil.unwrap_err().kode(), "bukan_kabkota");
    assert!(repositori.pengguna.semua().is_empty());
}

#[tokio::test]
async fn auth_02_menolak_username_yang_sudah_dipakai() {
    let repositori = Repositori::baru().await;
    repositori
        .buat(&data("admin", "Admin", JenisAkun::Admin))
        .await
        .unwrap();

    let hasil = repositori
        .buat(&data("admin", "Lain", JenisAkun::Admin))
        .await;

    assert_eq!(hasil.unwrap_err().kode(), "username_sudah_ada");
    assert_eq!(repositori.log.semua().len(), 1);
}

#[tokio::test]
async fn auth_02_menolak_nama_tampilan_kosong() {
    let repositori = Repositori::baru().await;

    let hasil = repositori
        .buat(&data("admin", "  ", JenisAkun::Admin))
        .await;

    assert_eq!(hasil.unwrap_err().kode(), "nama_tampilan_kosong");
}

#[tokio::test]
async fn log_01_akun_baru_dicatat_atas_nama_admin_dengan_entitas_akun_baru() {
    let repositori = Repositori::baru().await;

    let id = repositori
        .buat(&data("dpd-malang", "DPD", dpd("3507")))
        .await
        .unwrap();

    let harapan = EntriLog::baru(&konteks(), Aksi::AkunDibuat, Some(Entitas::pengguna(&id)));
    assert_eq!(repositori.log.semua(), [harapan]);
}
