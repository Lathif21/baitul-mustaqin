use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{NIK, buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

/// Admin yang sudah mendaftarkan satu santri sintetis di Kabupaten Malang.
async fn admin_dengan_santri(app: &Application) -> laravel::Result<Pengguna> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    Ok(admin)
}

/// `isian`: kata kunci dan tanggal lahir (`YYYY-MM-DD` atau kosong).
async fn kirim(app: &Application, oleh: &Pengguna, isian: [&str; 2]) -> TestResponse {
    let [kata, lahir] = isian;
    app.post("/santri/cari")
        .from("/santri/cari")
        .acting_as(oleh)
        .form([("kata", kata), ("tanggal_lahir", lahir)])
        .await
}

/// Mengirim kata kunci, lalu membuka halaman hasil dengan sesi yang sama.
async fn cari(app: &Application, oleh: &Pengguna, isian: [&str; 2]) -> TestResponse {
    let kirim = kirim(app, oleh, isian).await;
    kirim.assert_redirect_to("/santri/cari");
    app.get("/santri/cari")
        .acting_as(oleh)
        .with_cookies_from(&kirim)
        .await
}

#[laravel::test]
async fn san_03_nama_dicari_sebagian_tanpa_peduli_huruf_besar(
    app: Application,
) -> laravel::Result<()> {
    let admin = admin_dengan_santri(&app).await?;

    cari(&app, &admin, ["SINTETIS", "1999-03-12"])
        .await
        .assert_inertia()
        .component("santri/Cari")
        .has_count("hasil.santri", 1)
        .equals("hasil.santri.0.nomor", "2612063507001")
        .equals("hasil.santri.0.kabkota", "Kabupaten Malang");
    Ok(())
}

#[laravel::test]
async fn san_03_tanggal_lahir_berbeda_tidak_cocok(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_santri(&app).await?;

    cari(&app, &admin, ["Ahmad", "1999-03-13"])
        .await
        .assert_inertia()
        .has_count("hasil.santri", 0);
    Ok(())
}

#[laravel::test]
async fn san_03_mencari_dengan_nomor_santri_dan_nik(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_santri(&app).await?;

    cari(&app, &admin, ["2612063507001", ""])
        .await
        .assert_inertia()
        .has_count("hasil.santri", 1);
    cari(&app, &admin, [NIK, ""])
        .await
        .assert_inertia()
        .has_count("hasil.santri", 1);
    Ok(())
}

#[laravel::test]
async fn san_03_nama_tanpa_tanggal_lahir_ditolak(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_santri(&app).await?;

    kirim(&app, &admin, ["Ahmad", ""])
        .await
        .assert_redirect_back_with_errors(&["tanggal_lahir"]);
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_tidak_menemukan_santri_di_luar_wilayahnya(
    app: Application,
) -> laravel::Result<()> {
    admin_dengan_santri(&app).await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;

    cari(&app, &kota, [NIK, ""])
        .await
        .assert_inertia()
        .has_count("hasil.santri", 0);
    cari(&app, &malang, [NIK, ""])
        .await
        .assert_inertia()
        .has_count("hasil.santri", 1);
    Ok(())
}

#[laravel::test]
async fn san_03_santri_yang_dihapus_lunak_tidak_ditemukan(app: Application) -> laravel::Result<()> {
    let admin = admin_dengan_santri(&app).await?;
    db::query!("UPDATE santri SET deleted_at = now()")
        .update()
        .await?;

    cari(&app, &admin, [NIK, ""])
        .await
        .assert_inertia()
        .has_count("hasil.santri", 0);
    Ok(())
}

#[laravel::test]
async fn san_03_ringkasan_hanya_untuk_pengguna_yang_berhak(
    app: Application,
) -> laravel::Result<()> {
    let admin = admin_dengan_santri(&app).await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;
    let url = format!("/santri/{}", id_santri().await?);

    app.get(&url)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("santri/Ringkasan")
        .equals("santri.nama", "Ahmad Sintetis")
        .equals("santri.domisili.desa", "Tulungrejo");
    app.get(&url).acting_as(&kota).await.assert_not_found();
    let tidak_ada = "/santri/0190e4c1-0000-7000-8000-000000000000";
    app.get(tidak_ada)
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}
