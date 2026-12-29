use laravel::auth::{Auth, Authenticatable, RememberToken};
use laravel::hash::{Password, PasswordHash};
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::{cache, db, hash};
use serde::{Deserialize, Serialize};

use crate::bersama::GalatPenyimpanan;

use super::domain::{AkunMasuk, PemeriksaKredensial, RepositoriKunci, Role, StatusKunci, Username};

mod repositori_pengguna;
mod repositori_perangkat;

pub use repositori_pengguna::RepositoriPenggunaDatabase;
pub use repositori_perangkat::{PembuatTokenAcak, RepositoriPerangkatDatabase};

/// Akun web dan pos. Hash password dan remember token tidak pernah ikut ke halaman.
#[model(table = "pengguna")]
#[derive(Authenticatable)]
pub struct Pengguna {
    pub id: Uuid,
    #[auth(username)]
    pub username: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub nama_tampilan: String,
    pub role: String,
    pub dpd_id: Option<Uuid>,
    #[default]
    pub aktif: bool,
    #[default]
    #[serde(skip)]
    pub gagal_login: i32,
    #[serde(skip)]
    pub terkunci_sampai: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Pengguna {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    /// Role domain dari kolom `role` dan `dpd_id`; CHECK di tabel menjamin keduanya cocok.
    pub fn role_domain(&self) -> laravel::Result<Role> {
        match (self.role.as_str(), self.dpd_id) {
            ("admin", None) => Ok(Role::Admin),
            ("dpd", Some(dpd_id)) => Ok(Role::Dpd {
                dpd_id: dpd_id.to_string(),
            }),
            (role, _) => Err(laravel::Error::msg(format!(
                "role akun tidak dikenal: {role}"
            ))),
        }
    }
}

impl AkunMasuk for Pengguna {
    fn id(&self) -> String {
        self.id.to_string()
    }

    fn is_aktif(&self) -> bool {
        self.aktif
    }
}

/// Memeriksa password dari formulir login dengan hash bcrypt milik Laravel Rust.
pub struct KredensialFormulir<'a> {
    pub auth: &'a Auth<Pengguna>,
    pub password: &'a Password,
}

impl PemeriksaKredensial for KredensialFormulir<'_> {
    type Akun = Pengguna;

    async fn periksa(&self, username: &Username) -> Result<Option<Pengguna>, GalatPenyimpanan> {
        self.auth
            .validate(username.nilai(), self.password)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn cari_id(&self, username: &Username) -> Result<Option<String>, GalatPenyimpanan> {
        cari_id_pengguna(username).await
    }
}

async fn cari_id_pengguna(username: &Username) -> Result<Option<String>, GalatPenyimpanan> {
    let username = username.nilai();
    db::query!("SELECT id::text FROM pengguna WHERE username = {username}")
        .scalar::<String>()
        .await
        .map_err(GalatPenyimpanan::dari)
}

/// Login aplikasi pos (AUTH-06): rute API tidak punya sesi maupun guard, jadi password diperiksa
/// langsung dengan hash bcrypt. Hanya Admin aktif yang dianggap akun yang boleh masuk; akun DPD
/// dengan password benar diperlakukan seperti password salah agar role tidak bisa ditebak (D-53).
pub struct KredensialAdminPos<'a> {
    pub password: &'a Password,
}

/// Pengguna yang lolos pemeriksaan password lewat `KredensialAdminPos`.
pub struct AdminPos(pub Pengguna);

impl AkunMasuk for AdminPos {
    fn id(&self) -> String {
        self.0.id.to_string()
    }

    fn is_aktif(&self) -> bool {
        self.0.aktif && self.0.is_admin()
    }
}

impl PemeriksaKredensial for KredensialAdminPos<'_> {
    type Akun = AdminPos;

    async fn periksa(&self, username: &Username) -> Result<Option<AdminPos>, GalatPenyimpanan> {
        let akun = Pengguna::query()
            .filter(Pengguna::username.eq(username.nilai()))
            .first()
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let Some(akun) = akun else {
            // Waktu jawaban setara dengan akun yang ada, agar keberadaan akun tidak bisa ditebak.
            hash::make(self.password)
                .await
                .map_err(GalatPenyimpanan::dari)?;
            return Ok(None);
        };
        let cocok = hash::check(self.password, &akun.password).await;
        Ok(cocok.then_some(AdminPos(akun)))
    }

    async fn cari_id(&self, username: &Username) -> Result<Option<String>, GalatPenyimpanan> {
        cari_id_pengguna(username).await
    }
}

/// Status kunci akun yang ada disimpan di kolom `pengguna`; untuk username yang tidak ada, di
/// cache, agar perilaku keduanya sama dan keberadaan akun tidak bisa ditebak (OP-08).
pub struct RepositoriKunciDatabase;

/// Cukup lama agar hitungan username yang tidak ada tidak berbeda nyata dari akun yang ada.
const UMUR_KUNCI_CACHE_HARI: i64 = 30;

#[derive(Default, Serialize, Deserialize)]
struct KunciTersimpan {
    gagal: u32,
    terkunci_sampai: Option<Timestamp>,
}

impl RepositoriKunci for RepositoriKunciDatabase {
    async fn baca(&self, username: &Username) -> Result<StatusKunci, GalatPenyimpanan> {
        let tersimpan = match baca_dari_pengguna(username).await? {
            Some(tersimpan) => tersimpan,
            None => baca_dari_cache(username).await?,
        };
        Ok(ke_status(&tersimpan))
    }

    async fn simpan(
        &self,
        username: &Username,
        status: StatusKunci,
    ) -> Result<(), GalatPenyimpanan> {
        let tersimpan = dari_status(status)?;
        if simpan_ke_pengguna(username, &tersimpan).await? == 0 {
            let umur = UMUR_KUNCI_CACHE_HARI.days();
            cache::put(&kunci_cache(username), &tersimpan, umur)
                .await
                .map_err(GalatPenyimpanan::dari)?;
        }
        Ok(())
    }
}

fn kunci_cache(username: &Username) -> String {
    format!("kunci-login:{}", username.nilai())
}

async fn baca_dari_pengguna(
    username: &Username,
) -> Result<Option<KunciTersimpan>, GalatPenyimpanan> {
    let username = username.nilai();
    let baris =
        db::query!("SELECT gagal_login, terkunci_sampai FROM pengguna WHERE username = {username}")
            .select_one()
            .await
            .map_err(GalatPenyimpanan::dari)?;
    let Some(baris) = baris else {
        return Ok(None);
    };
    let gagal: i32 = baris
        .try_get("gagal_login")
        .map_err(GalatPenyimpanan::dari)?;
    Ok(Some(KunciTersimpan {
        gagal: u32::try_from(gagal).unwrap_or_default(),
        terkunci_sampai: baris
            .try_get("terkunci_sampai")
            .map_err(GalatPenyimpanan::dari)?,
    }))
}

async fn baca_dari_cache(username: &Username) -> Result<KunciTersimpan, GalatPenyimpanan> {
    let tersimpan: Option<KunciTersimpan> = cache::get(&kunci_cache(username))
        .await
        .map_err(GalatPenyimpanan::dari)?;
    Ok(tersimpan.unwrap_or_default())
}

async fn simpan_ke_pengguna(
    username: &Username,
    tersimpan: &KunciTersimpan,
) -> Result<u64, GalatPenyimpanan> {
    let (username, gagal) = (username.nilai(), i64::from(tersimpan.gagal));
    let terkunci_sampai = tersimpan.terkunci_sampai;
    db::query!(
        "UPDATE pengguna SET gagal_login = {gagal}, terkunci_sampai = {terkunci_sampai}
         WHERE username = {username}"
    )
    .update()
    .await
    .map_err(GalatPenyimpanan::dari)
}

fn ke_status(tersimpan: &KunciTersimpan) -> StatusKunci {
    let sampai = tersimpan.terkunci_sampai.map(crate::waktu::ke_waktu_sistem);
    StatusKunci::baru(tersimpan.gagal, sampai)
}

fn dari_status(status: StatusKunci) -> Result<KunciTersimpan, GalatPenyimpanan> {
    let terkunci_sampai = status
        .terkunci_sampai()
        .map(Timestamp::try_from)
        .transpose()
        .map_err(GalatPenyimpanan::dari)?;
    Ok(KunciTersimpan {
        gagal: status.gagal(),
        terkunci_sampai,
    })
}
