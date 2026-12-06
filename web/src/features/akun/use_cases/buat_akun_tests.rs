use super::*;
use crate::features::akun::memori::RepositoriPenggunaMemori;
use crate::features::dpd::memori::RepositoriDpdMemori;
use crate::features::wilayah::domain::Wilayah;
use crate::features::wilayah::memori::RepositoriWilayahMemori;

struct Repositori {
    pengguna: RepositoriPenggunaMemori,
    wilayah: RepositoriWilayahMemori,
    dpd: RepositoriDpdMemori,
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
        }
    }

    async fn buat(&self, data: &DataAkunBaru) -> Result<(), GagalBuatAkun> {
        let password = PasswordBaru::dari("password-sintetis").unwrap();
        BuatAkun::new(&self.pengguna, &self.wilayah, &self.dpd)
            .jalankan(data, &password)
            .await
    }
}

fn data(username: &str, nama_tampilan: &str, jenis: JenisAkun) -> DataAkunBaru {
    DataAkunBaru {
        username: Username::dari(username).unwrap(),
        nama_tampilan: nama_tampilan.to_owned(),
        jenis,
    }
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
}

#[tokio::test]
async fn auth_02_menolak_nama_tampilan_kosong() {
    let repositori = Repositori::baru().await;

    let hasil = repositori
        .buat(&data("admin", "  ", JenisAkun::Admin))
        .await;

    assert_eq!(hasil.unwrap_err().kode(), "nama_tampilan_kosong");
}
