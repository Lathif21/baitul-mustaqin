//! OP-15, D-98: perangkat pos bertoken menanyakan pembaruan dan mengunduh installernya dari
//! folder rilis privat `pos-rilis/<versi>/`.

use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use crate::bantuan::buat_admin;
use crate::perangkat::daftarkan;

async fn token(app: &Application) -> laravel::Result<String> {
    let admin = buat_admin("admin.pusat").await?;
    Ok(daftarkan(app, &admin).await?.token)
}

/// Rilis lengkap: installer, tanda tangan, dan catatan.
async fn simpan_rilis(versi: &str) -> laravel::Result<()> {
    storage::put(
        &format!("pos-rilis/{versi}/pos-setup.exe"),
        format!("installer {versi}"),
    )
    .await?;
    storage::put(
        &format!("pos-rilis/{versi}/pos-setup.exe.sig"),
        format!("sig-{versi}"),
    )
    .await?;
    storage::put(
        &format!("pos-rilis/{versi}/catatan.txt"),
        format!("Perbaikan {versi}"),
    )
    .await?;
    Ok(())
}

async fn tanya(app: &Application, token: &str, jalur: &str) -> TestResponse {
    app.get(format!("/api/pos/pembaruan/{jalur}"))
        .token(token)
        .await
}

#[laravel::test]
async fn op_15_tanpa_token_perangkat_ditolak(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    simpan_rilis("0.2.0").await?;

    app.get("/api/pos/pembaruan/windows/x86_64/0.1.0")
        .await
        .assert_unauthorized();
    app.get("/api/pos/pembaruan/unduh/0.2.0")
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn op_15_versi_terbaru_dikirim_dengan_tanda_tangan(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let token = token(&app).await?;
    simpan_rilis("0.1.0").await?;
    simpan_rilis("0.2.0").await?;

    let jawaban = tanya(&app, &token, "windows/x86_64/0.1.0").await;

    jawaban
        .assert_ok()
        .assert_json_path("version", "0.2.0")
        .assert_json_path("signature", "sig-0.2.0")
        .assert_json_path("notes", "Perbaikan 0.2.0");
    let url = jawaban.json()["url"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(url.ends_with("/api/pos/pembaruan/unduh/0.2.0"), "{url}");
    Ok(())
}

#[laravel::test]
async fn op_15_tanpa_pembaruan_bila_sudah_terbaru(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let token = token(&app).await?;
    simpan_rilis("0.2.0").await?;
    // Rilis tanpa tanda tangan belum lengkap dan tidak ditawarkan.
    storage::put("pos-rilis/0.3.0/pos-setup.exe", "installer 0.3.0").await?;

    tanya(&app, &token, "windows/x86_64/0.2.0")
        .await
        .assert_no_content();
    tanya(&app, &token, "linux/x86_64/0.1.0")
        .await
        .assert_no_content();
    Ok(())
}

#[laravel::test]
async fn op_15_tanpa_folder_rilis_tidak_ada_pembaruan(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let token = token(&app).await?;

    tanya(&app, &token, "windows/x86_64/0.1.0")
        .await
        .assert_no_content();
    Ok(())
}

#[laravel::test]
async fn op_15_installer_diunduh_perangkat(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let token = token(&app).await?;
    simpan_rilis("0.2.0").await?;

    let jawaban = tanya(&app, &token, "unduh/0.2.0").await;

    jawaban.assert_ok();
    assert_eq!(jawaban.text(), "installer 0.2.0");
    tanya(&app, &token, "unduh/0.9.0").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn op_15_versi_yang_bukan_angka_ditolak(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let token = token(&app).await?;
    simpan_rilis("0.2.0").await?;
    storage::put("rahasia.txt", "bukan untuk perangkat").await?;

    for jalur in [
        "unduh/..%2F..%2Frahasia.txt",
        "unduh/0.2",
        "unduh/00.2.0",
        "windows/x86_64/versi-asal",
    ] {
        tanya(&app, &token, jalur).await.assert_not_found();
    }
    Ok(())
}
