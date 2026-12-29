//! AUTH-05, D-76: Admin mendaftarkan perangkat pos; API pos hanya menerima token aktif.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::{buat_admin, siapkan_kabkota};
use crate::pendaftaran_santri::buat_dpd;

/// Perangkat yang baru didaftarkan Admin, dengan ID dan token yang ditampilkan sekali.
pub struct Terdaftar {
    pub id: String,
    pub token: String,
}

pub async fn daftarkan(app: &Application, admin: &Pengguna) -> laravel::Result<Terdaftar> {
    let jawaban = app
        .post("/perangkat")
        .acting_as(admin)
        .form([("nama", "Pos Utama")])
        .await;
    let token = token_flash(&jawaban)?;
    let id: Option<String> = db::query!("SELECT id::text FROM perangkat")
        .scalar()
        .await?;
    let id = id.ok_or_else(|| laravel::Error::msg("perangkat tidak tersimpan"))?;
    jawaban.assert_redirect_to(format!("/perangkat/{id}"));
    Ok(Terdaftar { id, token })
}

/// Token yang dibawa flash sesi ke halaman rincian.
fn token_flash(jawaban: &TestResponse) -> laravel::Result<String> {
    let token = jawaban
        .session("token_perangkat_baru")
        .and_then(|nilai| nilai.as_str());
    let token = token.ok_or_else(|| laravel::Error::msg("token tidak di-flash"))?;
    Ok(token.to_owned())
}

async fn jumlah_log(aksi: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM log_aktivitas WHERE aksi = {aksi} AND entitas = 'perangkat'"
    )
    .scalar()
    .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn auth_05_hanya_hash_token_yang_tersimpan(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;

    let terdaftar = daftarkan(&app, &admin).await?;

    let hash: Option<String> = db::query!("SELECT token_hash FROM perangkat")
        .scalar()
        .await?;
    assert_ne!(hash.as_deref(), Some(terdaftar.token.as_str()));
    assert_eq!(hash.map(|hash| hash.len()), Some(64));
    assert_eq!(terdaftar.token.len(), 40);
    assert_eq!(jumlah_log("perangkat_didaftarkan").await?, 1);
    Ok(())
}

#[laravel::test]
async fn auth_05_token_tidak_tampil_lagi_setelah_halaman_pertama(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let terdaftar = daftarkan(&app, &admin).await?;

    app.get(format!("/perangkat/{}", terdaftar.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("perangkat/Rincian")
        .equals("perangkat.nama", "Pos Utama")
        .equals("tokenBaru", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn auth_05_dpd_tidak_bisa_mengelola_perangkat(app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    app.get("/perangkat")
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    app.post("/perangkat")
        .acting_as(&dpd)
        .form([("nama", "Pos Liar")])
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn auth_05_nama_perangkat_wajib(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;

    app.post("/perangkat")
        .acting_as(&admin)
        .form([("nama", "")])
        .await
        .assert_invalid(&["nama"]);
    Ok(())
}

#[laravel::test]
async fn auth_05_api_pos_menolak_tanpa_token_atau_token_salah(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    daftarkan(&app, &admin).await?;

    app.get("/api/pos/perangkat").await.assert_unauthorized();
    app.get("/api/pos/perangkat")
        .token("token-karangan")
        .await
        .assert_unauthorized()
        .assert_json_path("kode", "token_tidak_sah");
    Ok(())
}

#[laravel::test]
async fn auth_05_token_aktif_dikenali_dan_sinkron_tercatat(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let terdaftar = daftarkan(&app, &admin).await?;

    app.get("/api/pos/perangkat")
        .token(&terdaftar.token)
        .await
        .assert_ok()
        .assert_json_path("id", terdaftar.id.as_str())
        .assert_json_path("nama", "Pos Utama");

    let sinkron: Option<bool> = db::query!("SELECT terakhir_sinkron_at IS NOT NULL FROM perangkat")
        .scalar()
        .await?;
    assert_eq!(sinkron, Some(true));
    Ok(())
}

#[laravel::test]
async fn auth_05_token_dicabut_berhenti_sinkron(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let terdaftar = daftarkan(&app, &admin).await?;

    app.post(format!("/perangkat/{}/cabut-token", terdaftar.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/perangkat/{}", terdaftar.id));

    app.get("/api/pos/perangkat")
        .token(&terdaftar.token)
        .await
        .assert_unauthorized();
    assert_eq!(jumlah_log("token_perangkat_dicabut").await?, 1);
    Ok(())
}

#[laravel::test]
async fn auth_05_token_baru_menggantikan_token_lama(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let lama = daftarkan(&app, &admin).await?;

    let jawaban = app
        .post(format!("/perangkat/{}/token-baru", lama.id))
        .acting_as(&admin)
        .await;
    let baru = token_flash(&jawaban)?;

    app.get("/api/pos/perangkat")
        .token(&lama.token)
        .await
        .assert_unauthorized();
    app.get("/api/pos/perangkat").token(&baru).await.assert_ok();
    assert_eq!(jumlah_log("token_perangkat_dibuat").await?, 1);
    Ok(())
}

#[laravel::test]
async fn auth_05_perangkat_yang_tidak_ada_404(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let karangan = laravel::str::uuid7().to_string();

    app.get(format!("/perangkat/{karangan}"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.post(format!("/perangkat/{karangan}/cabut-token"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}
