use std::time::{Duration, SystemTime};

use laravel::auth::{Auth, Authenticatable, RememberToken};
use laravel::hash::{Password, PasswordHash};
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::{cache, db};
use serde::{Deserialize, Serialize};

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    AkunBaru, AkunMasuk, GagalSimpanPengguna, PemeriksaKredensial, RepositoriKunci,
    RepositoriPengguna, StatusKunci, Username,
};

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

impl AkunMasuk for Pengguna {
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
    let sampai = tersimpan.terkunci_sampai.map(ke_waktu_sistem);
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

pub struct RepositoriPenggunaDatabase;

impl RepositoriPengguna for RepositoriPenggunaDatabase {
    async fn buat(&self, akun: &AkunBaru, password: &str) -> Result<(), GagalSimpanPengguna> {
        match sisipkan(akun, password).await {
            Ok(()) => Ok(()),
            Err(galat) if db::is_unique_violation(&galat) => {
                Err(GagalSimpanPengguna::UsernameSudahAda)
            }
            Err(galat) => Err(GalatPenyimpanan::dari(galat).into()),
        }
    }
}

/// Dalam savepoint, agar pelanggaran unik tidak membatalkan transaksi pemanggil.
async fn sisipkan(akun: &AkunBaru, password: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        laravel::model::create!(Pengguna {
            username: akun.username.nilai(),
            password: password,
            remember_token: None,
            nama_tampilan: &akun.nama_tampilan,
            role: akun.role.nama(),
            dpd_id: None,
        })
        .await
    })
    .await?;
    Ok(())
}

/// Waktu sekarang dari jam aplikasi, agar tes bisa memajukan waktu (`app.travel`).
pub fn waktu_sekarang() -> SystemTime {
    ke_waktu_sistem(laravel::now().timestamp())
}

/// Presisi detik cukup untuk masa kunci 15 menit.
fn ke_waktu_sistem(waktu: Timestamp) -> SystemTime {
    let detik = u64::try_from(waktu.as_second()).unwrap_or_default();
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik)
}
