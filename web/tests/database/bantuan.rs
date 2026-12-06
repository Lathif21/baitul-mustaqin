//! Data uji sintetis yang dipakai beberapa file tes.

use app::features::akun::domain::{PasswordBaru, Username};
use app::features::akun::infrastructure::{Pengguna, RepositoriPenggunaDatabase};
use app::features::akun::use_cases::{BuatAkun, DataAkunBaru, JenisAkun};
use app::features::dpd::infrastructure::RepositoriDpdDatabase;
use app::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use laravel::db;

pub const PASSWORD: &str = "password-uji-sintetis";

pub async fn buat_akun(username: &str, jenis: JenisAkun) -> laravel::Result<Pengguna> {
    let data = DataAkunBaru {
        username: Username::dari(username)?,
        nama_tampilan: format!("Uji {username}"),
        jenis,
    };
    BuatAkun::new(
        RepositoriPenggunaDatabase,
        RepositoriWilayahDatabase,
        RepositoriDpdDatabase,
    )
    .jalankan(&data, &PasswordBaru::dari(PASSWORD)?)
    .await?;
    Pengguna::first_where(Pengguna::username.eq(username))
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
