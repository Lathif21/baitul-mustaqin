use app::features::akun::domain::{CakupanWilayah, GagalUbahAkun, RepositoriPengguna};
use app::features::akun::infrastructure::{Pengguna, RepositoriPenggunaDatabase};
use app::features::akun::use_cases::JenisAkun;
use app::features::wilayah::domain::KodeWilayah;
use app::http::cakupan::cakupan_untuk;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use crate::bantuan::{PASSWORD, buat_admin, buat_akun, siapkan_kabkota};

const PASSWORD_BARU: &str = "password-baru-sintetis";

async fn buat_dpd(username: &str) -> laravel::Result<Pengguna> {
    siapkan_kabkota().await?;
    let kode_kabkota = KodeWilayah::dari("3507")?;
    buat_akun(username, JenisAkun::Dpd { kode_kabkota }).await
}

async fn kirim_akun_baru(
    app: &Application,
    admin: &Pengguna,
    isian: &[(&str, &str)],
) -> TestResponse {
    app.post("/akun").acting_as(admin).form(isian).await
}

fn isian_dpd<'a>(password: &'a str, konfirmasi: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("username", "dpd-malang"),
        ("nama_tampilan", "DPD Malang"),
        ("role", "dpd"),
        ("kode_kabkota", "3507"),
        ("password", password),
        ("password_confirmation", konfirmasi),
    ]
}

async fn coba_masuk(app: &Application, username: &str, password: &str) -> TestResponse {
    app.post("/masuk")
        .form([("username", username), ("password", password)])
        .await
}

#[laravel::test]
async fn auth_02_admin_melihat_daftar_akun(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    buat_dpd("dpd-malang").await?;

    app.get("/akun")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("dpd-malang")
        .assert_see("DPD Kabupaten Malang");
    Ok(())
}

#[laravel::test]
async fn auth_02_akun_dpd_tidak_bisa_membuka_kelola_akun(app: Application) -> laravel::Result<()> {
    let dpd = buat_dpd("dpd-malang").await?;

    app.get("/akun").acting_as(&dpd).await.assert_forbidden();
    app.post("/akun")
        .acting_as(&dpd)
        .form(isian_dpd(PASSWORD, PASSWORD))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn auth_02_admin_membuat_akun_dpd_yang_terhubung_ke_dpd_kabkota(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    siapkan_kabkota().await?;

    kirim_akun_baru(&app, &admin, &isian_dpd(PASSWORD, PASSWORD))
        .await
        .assert_redirect_to("/akun");

    let dpd = db::query!(
        "SELECT d.kode_kabkota FROM pengguna p JOIN dpd d ON d.id = p.dpd_id
         WHERE p.username = 'dpd-malang'"
    )
    .scalar::<String>()
    .await?;
    assert_eq!(dpd.as_deref(), Some("3507"));
    coba_masuk(&app, "dpd-malang", PASSWORD)
        .await
        .assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn auth_02_menolak_password_pendek_atau_konfirmasi_berbeda(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    siapkan_kabkota().await?;

    kirim_akun_baru(&app, &admin, &isian_dpd("pendek", "pendek"))
        .await
        .assert_invalid_messages(&[("password", "minimal 10 karakter")]);
    kirim_akun_baru(&app, &admin, &isian_dpd(PASSWORD, "lain-sekali-1"))
        .await
        .assert_invalid(&["password"]);
    Ok(())
}

#[laravel::test]
async fn auth_02_menolak_username_tidak_sah_atau_dpd_tanpa_kabkota(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    siapkan_kabkota().await?;

    let mut tanpa_kabkota = isian_dpd(PASSWORD, PASSWORD);
    tanpa_kabkota.retain(|(nama, _)| *nama != "kode_kabkota");
    kirim_akun_baru(&app, &admin, &tanpa_kabkota)
        .await
        .assert_invalid(&["kode_kabkota"]);
    let mut username_salah = isian_dpd(PASSWORD, PASSWORD);
    username_salah[0] = ("username", "dpd malang");
    kirim_akun_baru(&app, &admin, &username_salah)
        .await
        .assert_invalid(&["username"]);
    Ok(())
}

#[laravel::test]
async fn auth_02_akun_nonaktif_keluar_dari_sesi_dan_tidak_bisa_masuk(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    let dpd = buat_dpd("dpd-malang").await?;

    app.post(format!("/akun/{}/nonaktifkan", dpd.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let dpd = Pengguna::find(dpd.id).await?.or_abort(404)?;
    app.get("/")
        .acting_as(&dpd)
        .await
        .assert_redirect_to("/masuk");
    coba_masuk(&app, "dpd-malang", PASSWORD)
        .await
        .assert_invalid(&["username"]);
    Ok(())
}

#[laravel::test]
async fn auth_02_admin_tidak_bisa_menonaktifkan_akunnya_sendiri(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    app.post(format!("/akun/{}/nonaktifkan", admin.id))
        .acting_as(&admin)
        .await
        .assert_session_has("galat", "Anda tidak bisa menonaktifkan akun sendiri.");

    let jumlah_aktif = db::query!("SELECT count(*) FROM pengguna WHERE aktif")
        .scalar::<i64>()
        .await?;
    assert_eq!(jumlah_aktif, Some(1));
    Ok(())
}

async fn reset_password(app: &Application, admin: &Pengguna, akun: &Pengguna) -> TestResponse {
    let isian = [
        ("password", PASSWORD_BARU),
        ("password_confirmation", PASSWORD_BARU),
    ];
    app.put(format!("/akun/{}/password", akun.id))
        .acting_as(admin)
        .form(isian)
        .await
}

#[laravel::test]
async fn auth_02_reset_password_membuka_kunci_dan_mengganti_password(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    let dpd = buat_dpd("dpd-malang").await?;
    for _ in 0..5 {
        coba_masuk(&app, "dpd-malang", "password-salah").await;
    }

    reset_password(&app, &admin, &dpd)
        .await
        .assert_redirect_to("/akun");

    coba_masuk(&app, "dpd-malang", PASSWORD)
        .await
        .assert_invalid(&["username"]);
    coba_masuk(&app, "dpd-malang", PASSWORD_BARU)
        .await
        .assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn auth_02_akun_yang_tidak_ada_mendapat_404(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    app.get("/akun/0190f000-0000-7000-8000-000000000000/password")
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

/// Lewat HTTP Admin tidak pernah bisa menyentuh kasus ini kecuali dua Admin saling menonaktifkan
/// bersamaan, jadi repositorinya diuji langsung.
#[laravel::test]
async fn auth_02_database_menolak_menonaktifkan_admin_aktif_terakhir(
    _app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    let kedua = buat_admin("admin-2").await?;
    RepositoriPenggunaDatabase
        .nonaktifkan(&kedua.id.to_string())
        .await?;

    let hasil = RepositoriPenggunaDatabase
        .nonaktifkan(&admin.id.to_string())
        .await;

    assert!(matches!(hasil, Err(GagalUbahAkun::AdminAktifTerakhir)));
    Ok(())
}

#[laravel::test]
async fn auth_03_cakupan_admin_semua_dan_dpd_kabkota_dpd_nya(
    _app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    let dpd = buat_dpd("dpd-malang").await?;

    assert_eq!(cakupan_untuk(&admin).await?, CakupanWilayah::Semua);
    assert_eq!(
        cakupan_untuk(&dpd).await?,
        CakupanWilayah::Kabkota(KodeWilayah::dari("3507")?)
    );
    Ok(())
}
