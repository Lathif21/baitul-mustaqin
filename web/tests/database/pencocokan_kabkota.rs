use laravel::db;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;
use app::features::akun::use_cases::JenisAkun;
use app::features::wilayah::domain::KodeWilayah;

use crate::bantuan::{buat_akun, siapkan_kabkota};
use crate::impor::{admin_mengunggah_lembar, id_batch};

/// Jawa Timur, Kabupaten Malang, dan Kota Batu. KAB. BLITAR tidak ada di wilayah uji dan KAB MALNG
/// salah ketik, jadi keduanya masuk antrean manual.
async fn siapkan_wilayah() -> laravel::Result<()> {
    siapkan_kabkota().await?;
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES ('3579', 'Kota Batu', 'kabkota', '35', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn kode_untuk(teks: &str) -> laravel::Result<Option<String>> {
    let kode: Option<Option<String>> =
        db::query!("SELECT kode_kabkota FROM pencocokan_kabkota WHERE teks_asli = {teks}")
            .scalar()
            .await?;
    Ok(kode.flatten())
}

pub async fn id_untuk(teks: &str) -> laravel::Result<String> {
    let id: Option<String> =
        db::query!("SELECT id::text FROM pencocokan_kabkota WHERE teks_asli = {teks}")
            .scalar()
            .await?;
    id.ok_or_else(|| laravel::Error::msg("pencocokan tidak tersimpan"))
}

async fn admin_dengan_antrean(app: &Application) -> laravel::Result<Pengguna> {
    siapkan_wilayah().await?;
    admin_mengunggah_lembar(app).await
}

#[laravel::test]
async fn imp_03_kecocokan_pasti_otomatis_dan_sisanya_masuk_antrean(
    app: Application,
) -> laravel::Result<()> {
    admin_dengan_antrean(&app).await?;

    assert_eq!(kode_untuk("KAB MALANG").await?.as_deref(), Some("3507"));
    assert_eq!(kode_untuk("KOTA BATU").await?.as_deref(), Some("3579"));
    assert_eq!(kode_untuk("KAB BLITAR").await?, None);
    let otomatis: Option<i64> =
        db::query!("SELECT count(*) FROM pencocokan_kabkota WHERE diputuskan_oleh IS NOT NULL")
            .scalar()
            .await?;
    assert_eq!(otomatis, Some(0));
    Ok(())
}

#[laravel::test]
async fn imp_03_antrean_dan_hitungan_belum_cocok_tampil(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_antrean(&app).await?;
    let batch = id_batch().await?;

    app.get("/impor/kabkota")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("impor/Kabkota")
        .equals("pencocokan.0.teks", "KAB BLITAR")
        .equals("pencocokan.0.jumlahBaris", 1);
    app.get(format!("/impor/{batch}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("batch.kabkotaBelumCocok", 2);
    Ok(())
}

#[laravel::test]
async fn imp_03_admin_memilih_kab_kota_untuk_satu_teks(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_antrean(&app).await?;
    let id = id_untuk("KAB BLITAR").await?;

    app.post(format!("/impor/kabkota/{id}"))
        .from(&format!("/impor/kabkota/{id}"))
        .acting_as(&admin)
        .form(vec![("kode_kabkota", "3507".to_owned())])
        .await
        .assert_redirect_to("/impor/kabkota");

    assert_eq!(kode_untuk("KAB BLITAR").await?.as_deref(), Some("3507"));
    let oleh: Option<String> =
        db::query!("SELECT diputuskan_oleh::text FROM pencocokan_kabkota WHERE id = {id}::uuid")
            .scalar()
            .await?;
    assert_eq!(oleh, Some(admin.id.to_string()));
    Ok(())
}

#[laravel::test]
async fn imp_03_kode_yang_bukan_kab_kota_ditolak(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_antrean(&app).await?;
    let id = id_untuk("KAB BLITAR").await?;

    app.post(format!("/impor/kabkota/{id}"))
        .from(&format!("/impor/kabkota/{id}"))
        .acting_as(&admin)
        .form(vec![("kode_kabkota", "35".to_owned())])
        .await
        .assert_invalid(&["kode_kabkota"]);
    assert_eq!(kode_untuk("KAB BLITAR").await?, None);
    Ok(())
}

#[laravel::test]
async fn imp_03_dpd_tidak_boleh_membuka_antrean(app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    let kode_kabkota = KodeWilayah::dari("3507")?;
    let dpd = buat_akun("dpd.malang", JenisAkun::Dpd { kode_kabkota }).await?;
    app.get("/impor/kabkota")
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    Ok(())
}
