use app::features::dpd::domain::{GagalSimpanDpd, RepositoriDpd};
use app::features::dpd::infrastructure::RepositoriDpdDatabase;
use app::features::dpd::use_cases::{BuatDpd, GagalBuatDpd};
use app::features::wilayah::domain::KodeWilayah;
use app::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use laravel::db;
use laravel::testing::prelude::*;

async fn siapkan_wilayah() -> laravel::Result<()> {
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at) VALUES
         ('35', 'Jawa Timur', 'provinsi', NULL, now(), now()),
         ('3507', 'Kabupaten Malang', 'kabkota', '35', now(), now()),
         ('350701', 'Donomulyo', 'kecamatan', '3507', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

fn buat_dpd() -> BuatDpd<RepositoriWilayahDatabase, RepositoriDpdDatabase> {
    BuatDpd::new(RepositoriWilayahDatabase, RepositoriDpdDatabase)
}

async fn jumlah_dpd() -> laravel::Result<i64> {
    let jumlah = db::query!("SELECT count(*) FROM dpd")
        .scalar::<i64>()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn wil_03_menyimpan_dpd_baru_dengan_id_uuidv7(_app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;

    let dpd = buat_dpd().jalankan(&KodeWilayah::dari("3507")?).await?;

    let id = &dpd.id;
    let nama = db::query!("SELECT nama FROM dpd WHERE id = {id}::uuid AND kode_kabkota = '3507'")
        .scalar::<String>()
        .await?;
    assert_eq!(nama.as_deref(), Some("DPD Kabupaten Malang"));
    assert_eq!(dpd.id.chars().nth(14), Some('7'));
    Ok(())
}

#[laravel::test]
async fn wil_03_menolak_dpd_kedua_untuk_kabkota_yang_sama(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    let malang = KodeWilayah::dari("3507")?;
    buat_dpd().jalankan(&malang).await?;

    let kedua = buat_dpd().jalankan(&malang).await;

    assert!(matches!(kedua, Err(GagalBuatDpd::SudahAda)));
    Ok(())
}

#[laravel::test]
async fn wil_03_menolak_dpd_kedua_walau_pengecekan_aplikasi_terlewati(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    let malang = KodeWilayah::dari("3507")?;
    RepositoriDpdDatabase
        .buat(&malang, "DPD Kabupaten Malang")
        .await?;

    let kedua = RepositoriDpdDatabase.buat(&malang, "DPD Ganda").await;

    assert!(matches!(kedua, Err(GagalSimpanDpd::SudahAda)));
    assert_eq!(jumlah_dpd().await?, 1);
    Ok(())
}

#[laravel::test]
async fn wil_03_database_menolak_dpd_untuk_kode_yang_bukan_kabkota(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;

    let hasil = db::query!(
        "INSERT INTO dpd (id, kode_kabkota, nama, created_at, updated_at)
         VALUES ('01900000-0000-7000-8000-000000000001', '350701', 'DPD Salah', now(), now())"
    )
    .insert()
    .await;

    assert!(hasil.is_err_and(|galat| db::is_foreign_key_violation(&galat)));
    Ok(())
}
