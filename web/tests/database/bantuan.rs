//! Data uji sintetis yang dipakai beberapa file tes.

use app::features::akun::domain::{PasswordBaru, Username};
use app::features::akun::infrastructure::{Pengguna, RepositoriPenggunaDatabase};
use app::features::akun::use_cases::{BuatAkun, DataAkunBaru, JenisAkun};
use app::features::dpd::infrastructure::RepositoriDpdDatabase;
use app::features::dpd::use_cases::BuatDpd;
use app::features::log::infrastructure::RepositoriLogDatabase;
use app::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use app::http::konteks::konteks_tamu;
use laravel::db;

pub const PASSWORD: &str = "password-uji-sintetis";

pub async fn buat_akun(username: &str, jenis: JenisAkun) -> laravel::Result<Pengguna> {
    let data = DataAkunBaru {
        username: Username::dari(username)?,
        nama_tampilan: format!("Uji {username}"),
        jenis,
        password: PasswordBaru::dari(PASSWORD)?,
    };
    let dpd = BuatDpd::new(RepositoriWilayahDatabase, RepositoriDpdDatabase);
    let buat = BuatAkun::new(RepositoriPenggunaDatabase, dpd, RepositoriLogDatabase);
    let id = buat.jalankan(&data, &konteks_tamu()).await?;
    Pengguna::find(id.parse::<laravel::str::Uuid>()?)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna uji tidak tersimpan"))
}

pub async fn buat_admin(username: &str) -> laravel::Result<Pengguna> {
    buat_akun(username, JenisAkun::Admin).await
}

/// Jawa Timur dan Kabupaten Malang, cukup untuk akun DPD.
pub async fn siapkan_kabkota() -> laravel::Result<()> {
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at) VALUES
         ('35', 'Jawa Timur', 'provinsi', NULL, now(), now()),
         ('3507', 'Kabupaten Malang', 'kabkota', '35', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}
