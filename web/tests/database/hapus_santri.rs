//! D-101: Admin menghapus data pribadi santri atas permintaan (hak hapus UU PDP).

use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

async fn hapus(app: &Application, oleh: &Pengguna, santri: &str) -> TestResponse {
    let url = format!("/santri/{santri}/hapus");
    app.post(&url).from(&url).acting_as(oleh).await
}

async fn santri_terdaftar(app: &Application) -> laravel::Result<(Pengguna, String)> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    Ok((admin, id_santri().await?))
}

/// Santri yang belum dihapus lunak.
async fn santri_aktif() -> laravel::Result<Option<i64>> {
    db::query!("SELECT count(*) FROM santri WHERE deleted_at IS NULL")
        .scalar()
        .await
}

/// Santri yang data pribadinya kosong, tetapi nomor dan tanda hapusnya ada.
async fn santri_dikosongkan() -> laravel::Result<Option<i64>> {
    db::query!(
        "SELECT count(*) FROM santri WHERE nama = 'Data dihapus' AND nik IS NULL
           AND status_nik = 'belum_diisi' AND tempat_lahir IS NULL AND tanggal_lahir IS NULL
           AND pekerjaan IS NULL AND no_hp IS NULL AND email IS NULL AND foto_path IS NULL
           AND nomor_lama IS NULL AND nomor_identitas_lama IS NULL AND nomor_santri IS NOT NULL
           AND deleted_at IS NOT NULL AND data_pribadi_dihapus_at IS NOT NULL"
    )
    .scalar()
    .await
}

/// Domisili tanpa alamat detail dan RT/RW, dengan kode wilayah tetap.
async fn alamat_dikosongkan() -> laravel::Result<Option<i64>> {
    db::query!(
        "SELECT count(*) FROM domisili WHERE alamat_detail IS NULL AND rt IS NULL
           AND rw IS NULL AND kode_kabkota = '3507'"
    )
    .scalar()
    .await
}

#[laravel::test]
async fn d_101_data_pribadi_dan_alamat_dikosongkan(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let (admin, id) = santri_terdaftar(&app).await?;

    hapus(&app, &admin, &id)
        .await
        .assert_redirect_to("/santri")
        .assert_session_has("status", "Data pribadi santri dihapus.");

    assert_eq!(santri_dikosongkan().await?, Some(1));
    assert_eq!(alamat_dikosongkan().await?, Some(1));
    Ok(())
}

#[laravel::test]
async fn d_101_foto_terhapus_dan_log_tanpa_isi(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (admin, id) = santri_terdaftar(&app).await?;
    let foto: Option<String> = db::query!("SELECT foto_path FROM santri").scalar().await?;

    hapus(&app, &admin, &id).await.assert_redirect();

    disk.assert_missing(&foto.unwrap_or_default()).await;
    let log: Option<i64> = db::query!(
        "SELECT count(*) FROM log_aktivitas WHERE aksi = 'data_santri_dihapus'
           AND entitas_id = {id}::uuid AND alasan IS NULL"
    )
    .scalar()
    .await?;
    assert_eq!(log, Some(1));
    app.get(format!("/santri/{id}"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn d_101_dpd_tidak_bisa_menghapus(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let (_, id) = santri_terdaftar(&app).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    hapus(&app, &dpd, &id).await.assert_forbidden();
    assert_eq!(santri_aktif().await?, Some(1));
    Ok(())
}

#[laravel::test]
async fn d_101_ditolak_selama_izin_aktif(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let (admin, id) = santri_terdaftar(&app).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    let izin = format!("/santri/{id}/izin");
    app.post(&izin)
        .from(&izin)
        .acting_as(&dpd)
        .await
        .assert_redirect();

    hapus(&app, &admin, &id)
        .await
        .assert_redirect_back_with_errors(&["hapus"]);
    assert_eq!(santri_aktif().await?, Some(1));
    Ok(())
}
