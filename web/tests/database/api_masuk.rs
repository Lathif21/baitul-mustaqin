//! AUTH-06 (D-93): login online aplikasi pos lewat `POST /api/pos/masuk` dengan token perangkat.
//! Aturan sama dengan login web (OP-08, D-53), dan hanya Admin aktif yang diterima.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::bantuan::{PASSWORD, buat_admin, siapkan_kabkota};
use crate::pendaftaran_santri::buat_dpd;
use crate::perangkat::daftarkan as daftarkan_perangkat;

struct Siap {
    token: String,
    perangkat: String,
    admin: String,
}

async fn siapkan(app: &Application) -> laravel::Result<Siap> {
    siapkan_kabkota().await?;
    let admin = buat_admin("admin.pos").await?;
    let perangkat = daftarkan_perangkat(app, &admin).await?;
    buat_dpd("dpd.malang", "3507").await?;
    Ok(Siap {
        token: perangkat.token,
        perangkat: perangkat.id,
        admin: admin.id.to_string(),
    })
}

/// Username dan password yang dikirim pos.
async fn masuk(app: &Application, token: &str, (username, password): (&str, &str)) -> TestResponse {
    app.post("/api/pos/masuk")
        .token(token)
        .json(json!({ "username": username, "password": password }))
        .await
}

/// Sumber, perangkat, dan entitas entri log terakhir untuk aksi itu.
async fn log_terakhir(aksi: &str) -> laravel::Result<(String, Option<String>, Option<String>)> {
    let baris = db::query!(
        "SELECT sumber, perangkat_id::text AS perangkat, entitas_id::text AS entitas
         FROM log_aktivitas WHERE aksi = {aksi} ORDER BY created_at DESC LIMIT 1"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::Error::msg("entri log tidak ada"))?;
    Ok((
        baris.try_get("sumber")?,
        baris.try_get("perangkat")?,
        baris.try_get("entitas")?,
    ))
}

#[laravel::test]
async fn auth_06_admin_masuk_dan_tercatat_dari_perangkat(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    let jawaban = masuk(&app, &siap.token, ("Admin.Pos", PASSWORD)).await;

    jawaban.assert_ok();
    let isi = jawaban.json();
    assert_eq!(isi["pengguna_id"], siap.admin.as_str());
    assert_eq!(isi["nama_tampilan"], "Uji admin.pos");
    let (sumber, perangkat, _) = log_terakhir("login_berhasil").await?;
    assert_eq!((sumber.as_str(), perangkat), ("pos", Some(siap.perangkat)));
    Ok(())
}

#[laravel::test]
async fn auth_06_dpd_ditolak_dengan_pesan_yang_sama(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    let dpd = masuk(&app, &siap.token, ("dpd.malang", PASSWORD)).await;
    let salah = masuk(&app, &siap.token, ("admin.pos", "password-keliru-sekali")).await;

    for jawaban in [dpd, salah] {
        jawaban.assert_unprocessable();
        assert_eq!(jawaban.json()["kode"], "kredensial_salah");
        assert_eq!(jawaban.json()["pesan"], "Username atau password salah.");
    }
    Ok(())
}

#[laravel::test]
async fn op_08_terkunci_setelah_lima_kali_gagal(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    for _ in 0..5 {
        masuk(&app, &siap.token, ("admin.pos", "password-keliru-sekali")).await;
    }

    let jawaban = masuk(&app, &siap.token, ("admin.pos", PASSWORD)).await;

    jawaban.assert_unprocessable();
    assert_eq!(jawaban.json()["kode"], "akun_terkunci");
    let (sumber, perangkat, entitas) = log_terakhir("login_gagal").await?;
    assert_eq!((sumber.as_str(), perangkat), ("pos", Some(siap.perangkat)));
    assert_eq!(entitas, Some(siap.admin));
    Ok(())
}

#[laravel::test]
async fn auth_05_masuk_tanpa_token_ditolak(app: Application) -> laravel::Result<()> {
    siapkan(&app).await?;

    app.post("/api/pos/masuk")
        .json(json!({ "username": "admin.pos", "password": PASSWORD }))
        .await
        .assert_unauthorized();
    Ok(())
}
