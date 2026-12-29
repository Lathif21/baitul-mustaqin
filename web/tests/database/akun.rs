use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use crate::bantuan::{PASSWORD, buat_admin};

const PESAN_SALAH: &str = "Username atau password salah.";
const PESAN_TERKUNCI: &str = "Terlalu banyak percobaan gagal.";

async fn coba_masuk(app: &Application, username: &str, password: &str) -> TestResponse {
    app.post("/masuk")
        .form([("username", username), ("password", password)])
        .await
}

async fn gagal_berulang(app: &Application, username: &str, kali: usize) {
    for _ in 0..kali {
        coba_masuk(app, username, "password-salah").await;
    }
}

#[laravel::test]
async fn auth_01_masuk_dengan_username_tanpa_peduli_huruf_besar(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    coba_masuk(&app, " Admin ", PASSWORD)
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&admin);
    Ok(())
}

#[laravel::test]
async fn auth_01_pesan_sama_untuk_password_salah_dan_username_tidak_ada(
    app: Application,
) -> laravel::Result<()> {
    buat_admin("admin").await?;

    coba_masuk(&app, "admin", "password-salah")
        .await
        .assert_invalid_messages(&[("username", PESAN_SALAH)])
        .assert_guest();
    coba_masuk(&app, "tidak-ada", PASSWORD)
        .await
        .assert_invalid_messages(&[("username", PESAN_SALAH)]);
    Ok(())
}

#[laravel::test]
async fn auth_02_akun_nonaktif_tidak_bisa_masuk(app: Application) -> laravel::Result<()> {
    buat_admin("admin").await?;
    db::query!("UPDATE pengguna SET aktif = false WHERE username = 'admin'")
        .update()
        .await?;

    coba_masuk(&app, "admin", PASSWORD)
        .await
        .assert_invalid_messages(&[("username", PESAN_SALAH)])
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn auth_01_mengunci_akun_lima_belas_menit_setelah_lima_gagal(
    app: Application,
) -> laravel::Result<()> {
    buat_admin("admin").await?;
    gagal_berulang(&app, "admin", 5).await;

    coba_masuk(&app, "admin", PASSWORD)
        .await
        .assert_invalid_messages(&[("username", PESAN_TERKUNCI)])
        .assert_guest();

    app.travel(15.minutes());
    coba_masuk(&app, "admin", PASSWORD)
        .await
        .assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn auth_01_username_tidak_ada_juga_terkunci_setelah_lima_gagal(
    app: Application,
) -> laravel::Result<()> {
    gagal_berulang(&app, "tidak-ada", 5).await;

    coba_masuk(&app, "tidak-ada", PASSWORD)
        .await
        .assert_invalid_messages(&[("username", PESAN_TERKUNCI)]);
    Ok(())
}

#[laravel::test]
async fn auth_01_tamu_diarahkan_ke_halaman_masuk(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_redirect_to("/masuk");
    Ok(())
}

#[laravel::test]
async fn auth_01_keluar_mengakhiri_sesi(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    app.post("/keluar")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/masuk")
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn d_51_sesi_berakhir_setelah_dua_belas_jam_tanpa_aktivitas(
    app: Application,
) -> laravel::Result<()> {
    assert_eq!(app.config().session.lifetime, 12.hours());
    Ok(())
}

#[laravel::test]
async fn d_51_perintah_membuat_admin_dengan_password_acak_yang_bisa_dipakai_masuk(
    app: Application,
) -> laravel::Result<()> {
    let hasil = app.command("akun:buat-admin admin Admin").await;
    hasil.assert_successful();
    let password = hasil.output().trim().to_owned();

    assert_eq!(password.chars().count(), 16);
    coba_masuk(&app, "admin", &password)
        .await
        .assert_redirect_to("/");
    Ok(())
}

#[laravel::test]
async fn d_51_perintah_menolak_username_yang_sudah_dipakai(
    app: Application,
) -> laravel::Result<()> {
    buat_admin("admin").await?;

    app.command("akun:buat-admin admin Admin")
        .await
        .assert_failed()
        .assert_error_output_contains("Username sudah dipakai.");
    Ok(())
}

#[laravel::test]
async fn auth_02_database_menolak_akun_dpd_tanpa_dpd(_app: Application) -> laravel::Result<()> {
    let hasil = db::query!(
        "INSERT INTO pengguna (id, username, password, nama_tampilan, role, created_at, updated_at)
         VALUES (gen_random_uuid(), 'dpd-uji', 'x', 'DPD Uji', 'dpd', now(), now())"
    )
    .insert()
    .await;

    assert!(hasil.is_err_and(|galat| db::is_check_violation(&galat)));
    Ok(())
}

async fn lokasi_alihkan_tamu(app: &Application, ip: [u8; 4]) -> String {
    let respons = app
        .get("/")
        .with_ip(ip)
        .header("x-forwarded-proto", "https")
        .await;
    respons.assert_redirect();
    respons.header("location").unwrap_or_default().to_owned()
}

#[laravel::test]
async fn auth_01_proxy_lokal_menjaga_https_saat_mengalihkan_ke_masuk(
    app: Application,
) -> laravel::Result<()> {
    let lokasi = lokasi_alihkan_tamu(&app, [127, 0, 0, 1]).await;

    assert!(lokasi.starts_with("https://"), "lokasi: {lokasi}");
    Ok(())
}

#[laravel::test]
async fn auth_01_header_proxy_dari_luar_diabaikan(app: Application) -> laravel::Result<()> {
    let lokasi = lokasi_alihkan_tamu(&app, [203, 0, 113, 7]).await;

    assert!(lokasi.starts_with("http://"), "lokasi: {lokasi}");
    Ok(())
}
