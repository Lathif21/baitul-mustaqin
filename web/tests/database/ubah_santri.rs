use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

/// Isian ubah yang tetap cocok dengan NIK sintetis (laki-laki, 12-03-1999).
fn isian(nama: &str, tanggal_lahir: &str) -> Vec<(&'static str, String)> {
    let isian = [
        ("jenis_kelamin", "L"),
        ("tempat_lahir", "Blitar"),
        ("no_hp", "0813-1111-2222"),
        ("pekerjaan", "Petani"),
    ];
    let mut isian: Vec<_> = isian.map(|(k, v)| (k, v.to_owned())).to_vec();
    isian.push(("nama", nama.to_owned()));
    isian.push(("tanggal_lahir", tanggal_lahir.to_owned()));
    isian
}

async fn ubah(app: &Application, oleh: &Pengguna, isian: Vec<(&str, String)>) -> TestResponse {
    let url = format!("/santri/{}/ubah", id_santri().await.unwrap_or_default());
    app.post(&url).from(&url).acting_as(oleh).form(isian).await
}

async fn santri_terdaftar(app: &Application) -> laravel::Result<Pengguna> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    Ok(admin)
}

#[laravel::test]
async fn d_100_admin_mengubah_data_dan_log_tanpa_isi(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let admin = santri_terdaftar(&app).await?;
    let id = id_santri().await?;

    ubah(&app, &admin, isian(" Ahmad Koreksi ", "1999-03-12"))
        .await
        .assert_redirect_to(format!("/santri/{id}"))
        .assert_session_has("status", "Data santri tersimpan.");

    let nama: Option<String> = db::query!("SELECT nama FROM santri").scalar().await?;
    assert_eq!(nama.as_deref(), Some("Ahmad Koreksi"));
    let log: Option<i64> = db::query!(
        "SELECT count(*) FROM log_aktivitas
         WHERE aksi = 'santri_diubah' AND entitas_id = {id}::uuid"
    )
    .scalar()
    .await?;
    assert_eq!(log, Some(1));
    Ok(())
}

#[laravel::test]
async fn d_100_dpd_tidak_bisa_mengubah_data(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    santri_terdaftar(&app).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    ubah(&app, &dpd, isian("Ahmad Koreksi", "1999-03-12"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn d_100_tanggal_lahir_harus_cocok_dengan_nik(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let admin = santri_terdaftar(&app).await?;

    ubah(&app, &admin, isian("Ahmad", "1999-03-13"))
        .await
        .assert_redirect_back_with_errors(&["tanggal_lahir"]);
    Ok(())
}

#[laravel::test]
async fn d_100_foto_baru_menggantikan_foto_lama(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = santri_terdaftar(&app).await?;
    let lama: Option<String> = db::query!("SELECT foto_path FROM santri").scalar().await?;
    let url = format!("/santri/{}/ubah", id_santri().await?);

    app.post(&url)
        .from(&url)
        .acting_as(&admin)
        .attach("foto", Attachment::fake_image("baru.png", 300, 400))
        .form(isian("Ahmad", "1999-03-12"))
        .await
        .assert_redirect();

    let baru: Option<String> = db::query!("SELECT foto_path FROM santri").scalar().await?;
    assert_ne!(baru, lama);
    disk.assert_exists(&baru.unwrap_or_default()).await;
    disk.assert_missing(&lama.unwrap_or_default()).await;
    Ok(())
}
