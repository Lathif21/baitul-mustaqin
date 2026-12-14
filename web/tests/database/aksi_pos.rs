//! OFF-02, D-83: aksi pos yang ditolak tampil di web untuk Admin dan DPD (wilayahnya), dan Admin
//! menandainya sudah ditinjau dengan catatan wajib.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};
use crate::pendaftaran_santri::buat_dpd;

/// Santri sintetis di contoh aksi pos (`fixtures/aksi/`), berdomisili di 3507.
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";
const TANPA_IZIN: [&str; 2] = ["scan_masuk", "tanpa_izin"];
const NAMA_KOSONG: [&str; 2] = ["jenis_barang_baru", "nama_kosong_ditolak"];

/// Kirim satu contoh aksi yang ditolak; mengembalikan ID aksinya.
async fn kirim_ditolak(
    app: &Application,
    siap: &Siap,
    contoh: [&str; 2],
) -> laravel::Result<String> {
    let satu = contoh_bernama(contoh[0], contoh[1])?;
    jalankan(app, siap, &satu).await?.assert_ok();
    let id = satu["aksi"]["id"].as_str().map(str::to_owned);
    id.ok_or_else(|| laravel::Error::msg("contoh tanpa ID aksi"))
}

/// Kirim formulir tinjauan `(ID aksi, catatan)` atas nama pengguna itu.
async fn tinjau(app: &Application, oleh: &Pengguna, isian: (&str, &str)) -> TestResponse {
    let (aksi_id, catatan) = isian;
    app.post(format!("/aksi-pos/{aksi_id}/tinjau"))
        .acting_as(oleh)
        .form([("catatan", catatan)])
        .await
}

/// Akun DPD Kabupaten Malang yang dibuat `siapkan`.
async fn dpd_malang() -> laravel::Result<Pengguna> {
    let dpd = Pengguna::first_where(Pengguna::username.eq("dpd.malang")).await?;
    dpd.or_abort(404)
}

/// DPD Kota Malang, di luar domisili santri contoh.
async fn dpd_kota() -> laravel::Result<Pengguna> {
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES ('3573', 'Kota Malang', 'kabkota', '35', now(), now())"
    )
    .insert()
    .await?;
    buat_dpd("dpd.kota", "3573").await
}

/// Halaman "Perlu ditinjau" yang dibuka pengguna itu.
async fn daftar_oleh(app: &Application, oleh: &Pengguna) -> laravel::inertia::AssertablePage {
    app.get("/aksi-pos").acting_as(oleh).await.assert_inertia()
}

async fn status_aksi(aksi_id: &str) -> laravel::Result<Option<String>> {
    db::query!("SELECT status FROM aksi_perangkat WHERE id = {aksi_id}::uuid")
        .scalar()
        .await
}

#[laravel::test]
async fn off_02_aksi_ditolak_tampil_dengan_alasan_dan_santri_tanpa_isi(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;

    daftar_oleh(&app, &siap.admin)
        .await
        .has_count("aksi", 1)
        .scope("aksi.0", |aksi| {
            aksi.equals("id", aksi_id.as_str())
                .equals("jenis", "scan_masuk")
                .equals("terjadiAt", "2026-12-13T01:15:20Z")
                .has("perangkat")
                .equals("adminPos", "admin.pos")
                .equals("alasan", "Santri tidak punya izin aktif.")
                .equals("santri.id", SANTRI)
                .has("santri.nomor")
                .has("santri.nama")
                .equals("tinjauan", serde_json::Value::Null)
        });
    Ok(())
}

#[laravel::test]
async fn off_02_admin_membuka_tab_perlu_ditinjau_dengan_jumlahnya(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    kirim_ditolak(&app, &siap, TANPA_IZIN).await?;

    daftar_oleh(&app, &siap.admin)
        .await
        .component("aksi-pos/Daftar")
        .equals("tab", "ditolak")
        .equals("perluDitinjau", 1)
        .equals("bolehMeninjau", true);
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_hanya_melihat_aksi_santri_wilayahnya(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    // Penyiapan contoh mengosongkan domisili, jadi contoh bersantri dikirim terakhir.
    kirim_ditolak(&app, &siap, NAMA_KOSONG).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;
    let (dpd_malang, dpd_kota) = (dpd_malang().await?, dpd_kota().await?);

    daftar_oleh(&app, &siap.admin).await.has_count("aksi", 2);
    daftar_oleh(&app, &dpd_malang)
        .await
        .equals("perluDitinjau", 1)
        .equals("bolehMeninjau", false)
        .has_count("aksi", 1)
        .equals("aksi.0.id", aksi_id.as_str());
    daftar_oleh(&app, &dpd_kota)
        .await
        .equals("perluDitinjau", 0)
        .has_count("aksi", 0);
    Ok(())
}

#[laravel::test]
async fn off_02_admin_menandai_aksi_ditinjau_dengan_catatan(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;

    let isian = (aksi_id.as_str(), " Izin terbit ulang. ");
    tinjau(&app, &siap.admin, isian)
        .await
        .assert_redirect_to("/aksi-pos");

    let ditinjau = app.get("/aksi-pos?status=ditinjau").acting_as(&siap.admin);
    ditinjau
        .await
        .assert_inertia()
        .equals("perluDitinjau", 0)
        .has_count("aksi", 1)
        .equals("aksi.0.tinjauan.oleh", "admin.pos")
        .equals("aksi.0.tinjauan.catatan", "Izin terbit ulang.")
        .equals("aksi.0.tinjauan.waktu", "2026-12-13T02:30:00Z");
    assert_eq!(log_tinjauan().await?, Some(aksi_id));
    Ok(())
}

/// Entitas log tinjauan; alasan kosong agar catatan tidak masuk log.
async fn log_tinjauan() -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT entitas_id FROM log_aktivitas
         WHERE aksi = 'aksi_pos_ditinjau' AND entitas = 'aksi_perangkat' AND alasan IS NULL"
    )
    .scalar()
    .await
}

#[laravel::test]
async fn off_02_catatan_tinjauan_wajib(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;

    tinjau(&app, &siap.admin, (&aksi_id, "   "))
        .await
        .assert_invalid(&["catatan"]);
    tinjau(&app, &siap.admin, (&aksi_id, &"a".repeat(501)))
        .await
        .assert_invalid(&["catatan"]);

    assert_eq!(status_aksi(&aksi_id).await?.as_deref(), Some("ditolak"));
    Ok(())
}

#[laravel::test]
async fn auth_04_dpd_tidak_bisa_meninjau_aksi(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;
    let dpd = dpd_malang().await?;

    app.get(format!("/aksi-pos/{aksi_id}/tinjau"))
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    tinjau(&app, &dpd, (&aksi_id, "Catatan."))
        .await
        .assert_forbidden();

    assert_eq!(status_aksi(&aksi_id).await?.as_deref(), Some("ditolak"));
    Ok(())
}

#[laravel::test]
async fn off_02_aksi_diterima_tidak_bisa_ditinjau(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let satu = contoh_bernama("scan_masuk", "diterima_tanpa_penitipan")?;
    jalankan(&app, &siap, &satu).await?.assert_ok();
    let aksi_id = satu["aksi"]["id"].as_str().unwrap_or_default();

    app.get(format!("/aksi-pos/{aksi_id}/tinjau"))
        .acting_as(&siap.admin)
        .await
        .assert_not_found();
    tinjau(&app, &siap.admin, (aksi_id, "Catatan."))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn off_02_aksi_yang_sudah_ditinjau_tidak_ditinjau_lagi(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;
    tinjau(&app, &siap.admin, (&aksi_id, "Pertama.")).await;

    tinjau(&app, &siap.admin, (&aksi_id, "Kedua."))
        .await
        .assert_redirect_to("/aksi-pos");

    let catatan: Option<String> =
        db::query!("SELECT catatan_tinjau FROM aksi_perangkat WHERE id = {aksi_id}::uuid")
            .scalar()
            .await?;
    assert_eq!(catatan.as_deref(), Some("Pertama."));
    Ok(())
}

#[laravel::test]
async fn off_02_database_menolak_tinjauan_tanpa_catatan(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let aksi_id = kirim_ditolak(&app, &siap, TANPA_IZIN).await?;

    let hasil = db::query!(
        "UPDATE aksi_perangkat SET status = 'ditinjau', ditinjau_at = now()
         WHERE id = {aksi_id}::uuid"
    )
    .update()
    .await;

    assert!(hasil.is_err_and(|galat| db::is_check_violation(&galat)));
    Ok(())
}
