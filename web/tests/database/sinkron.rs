//! OFF-01, OFF-03, PRIV-06, D-78: aplikasi pos menarik data per tabel dengan cursor, satu santri
//! yang di-scan, dan foto santri yang punya izin aktif.

use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};
use crate::perangkat::daftarkan as daftarkan_perangkat;

/// Token perangkat terdaftar dan ID santri sintetis lengkap (NIK, HP, alamat, foto).
struct Siap {
    token: String,
    santri: String,
}

async fn siapkan(app: &Application) -> laravel::Result<Siap> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001").await.assert_redirect();
    let token = daftarkan_perangkat(app, &admin).await?.token;
    siang_ini(app)?;
    Ok(Siap {
        token,
        santri: id_santri().await?,
    })
}

/// Satu jam setelah data dibuat, sehingga jeda cursor sudah lewat.
fn siang_ini(app: &Application) -> laravel::Result<()> {
    app.travel_to("2026-12-06T04:00:00Z".parse::<Timestamp>()?);
    Ok(())
}

async fn tarik(app: &Application, token: &str, jalur: &str) -> TestResponse {
    app.get(format!("/api/pos/tarik/{jalur}"))
        .token(token)
        .await
}

#[laravel::test]
async fn off_03_santri_ditarik_hanya_dengan_kolom_ringkas(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    let jawaban = tarik(&app, &siap.token, "santri").await;

    jawaban
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", siap.santri.as_str())
        .assert_json_path("data.0.dihapus", false)
        .assert_json_path("data.0.jumlah_kedatangan_sistem", 0)
        .assert_json_path("selesai", true);
    let baris = jawaban.json()["data"][0].clone();
    let mut kolom: Vec<String> = baris
        .as_object()
        .map(|objek| objek.keys().cloned().collect())
        .unwrap_or_default();
    kolom.sort();
    assert_eq!(kolom, KOLOM_SANTRI);
    Ok(())
}

/// Tanpa NIK, tempat lahir, HP, email, alamat, atau foto (PRIV-03).
const KOLOM_SANTRI: [&str; 10] = [
    "dihapus",
    "id",
    "jenis_kelamin",
    "jumlah_kedatangan_sebelumnya",
    "jumlah_kedatangan_sistem",
    "keluar_terakhir_at",
    "nama",
    "nomor_santri",
    "status_nik",
    "tanggal_lahir",
];

#[laravel::test]
async fn off_03_cursor_hanya_membawa_perubahan_berikutnya(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let pertama = tarik(&app, &siap.token, "santri").await;
    let cursor = pertama.json()["cursor"]
        .as_str()
        .unwrap_or_default()
        .to_owned();

    tarik(&app, &siap.token, &format!("santri?cursor={cursor}"))
        .await
        .assert_json_count_at("data", 0)
        .assert_json_path("cursor", cursor.as_str());
    db::query!("UPDATE santri SET deleted_at = now(), updated_at = '2026-12-06T03:30:00Z'")
        .update()
        .await?;

    tarik(&app, &siap.token, &format!("santri?cursor={cursor}"))
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.dihapus", true);
    Ok(())
}

#[laravel::test]
async fn off_03_baris_yang_baru_berubah_menunggu_tarikan_berikutnya(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    db::query!("UPDATE santri SET updated_at = '2026-12-06T03:59:58Z'")
        .update()
        .await?;

    tarik(&app, &siap.token, "santri")
        .await
        .assert_json_count_at("data", 0)
        .assert_json_path("selesai", true);
    Ok(())
}

#[laravel::test]
async fn off_03_loker_awal_ditarik_semua_dalam_satu_halaman(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    db::query!("UPDATE loker SET updated_at = '2026-12-06T01:00:00Z'")
        .update()
        .await?;

    tarik(&app, &siap.token, "loker")
        .await
        .assert_json_count_at("data", 200)
        .assert_json_missing_path("data.0.created_at")
        .assert_json_path("selesai", true);
    Ok(())
}

#[laravel::test]
async fn off_03_tabel_atau_cursor_tidak_sah_ditolak(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    tarik(&app, &siap.token, "pengguna")
        .await
        .assert_not_found();
    tarik(&app, &siap.token, "santri?cursor=abc")
        .await
        .assert_status(422)
        .assert_json_path("kode", "cursor_tidak_sah");
    app.get("/api/pos/tarik/santri").await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn off_03_santri_yang_discan_ditarik_bersama_izin_aktifnya(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    terbitkan_izin(&app, &siap.santri).await?;

    app.get(format!("/api/pos/santri/{}", siap.santri))
        .token(&siap.token)
        .await
        .assert_ok()
        .assert_json_path("santri.id", siap.santri.as_str())
        .assert_json_missing_path("santri.nik")
        .assert_json_count_at("izin", 1)
        .assert_json_count_at("kedatangan", 0);
    let lain = laravel::str::uuid7();
    let jalur = format!("/api/pos/santri/{lain}");
    app.get(jalur).token(&siap.token).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn priv_06_foto_hanya_untuk_santri_dengan_izin_aktif(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let jalur = format!("/api/pos/santri/{}/foto", siap.santri);

    app.get(&jalur).token(&siap.token).await.assert_not_found();
    terbitkan_izin(&app, &siap.santri).await?;

    app.get(&jalur).token(&siap.token).await.assert_ok();
    app.get(&jalur).await.assert_unauthorized();
    Ok(())
}

/// Izin aktif dari DPD domisili santri, lewat halaman web seperti biasa.
async fn terbitkan_izin(app: &Application, santri: &str) -> laravel::Result<()> {
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    let formulir = format!("/santri/{santri}/izin");
    app.post(&formulir)
        .from(&formulir)
        .acting_as(&dpd)
        .await
        .assert_redirect();
    Ok(())
}
