//! TTP-04, D-85: Admin mencatat kejadian penitipan (hilang, rusak, tidak sesuai) dengan keterangan
//! wajib, juga untuk penitipan yang sudah diambil. Riwayat kedatangan menautkan penitipannya.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};

/// Santri dan penitipan sintetis di `fixtures/aksi/scan_keluar.json`; scan keluar contoh
/// mengembalikan barangnya dengan tanda terima.
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";
const PENITIPAN: &str = "0193f3a0-0000-7000-8000-000000000b01";

async fn siapkan_penitipan_diambil(app: &Application) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let satu = contoh_bernama("scan_keluar", "diterima_dengan_pengambilan_tanda_terima")?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(siap)
}

/// Kirim formulir kejadian `(jenis, keterangan)`.
async fn catat(app: &Application, oleh: &Pengguna, isian: [&str; 2]) -> TestResponse {
    let [jenis, keterangan] = isian;
    app.post(format!("/penitipan/{PENITIPAN}/kejadian"))
        .acting_as(oleh)
        .form([("jenis", jenis), ("keterangan", keterangan)])
        .await
}

async fn halaman_kejadian(app: &Application, oleh: &Pengguna) -> laravel::inertia::AssertablePage {
    let halaman = app
        .get(format!("/penitipan/{PENITIPAN}/kejadian"))
        .acting_as(oleh);
    let halaman = halaman.await.assert_inertia();
    halaman.component("penitipan/Kejadian");
    halaman
}

async fn jumlah_kejadian() -> laravel::Result<Option<i64>> {
    db::query!("SELECT count(*) FROM kejadian_penitipan")
        .scalar()
        .await
}

#[laravel::test]
async fn ttp_04_admin_mencatat_kejadian_penitipan_yang_sudah_diambil(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan_penitipan_diambil(&app).await?;

    catat(&app, &siap.admin, ["rusak", " Layar ponsel retak. "])
        .await
        .assert_redirect_to(format!("/penitipan/{PENITIPAN}/kejadian"));

    halaman_kejadian(&app, &siap.admin)
        .await
        .equals("penitipan.loker", "PA-901")
        .equals("penitipan.diambilAt", "2026-12-13T01:15:00Z")
        .has_count("kejadian", 1)
        .equals("kejadian.0.jenis", "rusak")
        .equals("kejadian.0.keterangan", "Layar ponsel retak.")
        .equals("kejadian.0.oleh", "admin.pos")
        .equals("kejadian.0.waktu", "2026-12-13T02:30:00Z");
    assert_eq!(log_kejadian().await?.as_deref(), Some(PENITIPAN));
    Ok(())
}

/// Entitas log kejadian; alasan kosong agar keterangan tidak masuk log.
async fn log_kejadian() -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT entitas_id FROM log_aktivitas
         WHERE aksi = 'kejadian_penitipan_dicatat' AND entitas = 'penitipan' AND alasan IS NULL"
    )
    .scalar()
    .await
}

#[laravel::test]
async fn ttp_04_riwayat_kedatangan_menautkan_penitipannya(app: Application) -> laravel::Result<()> {
    let siap = siapkan_penitipan_diambil(&app).await?;

    app.get(format!("/santri/{SANTRI}"))
        .acting_as(&siap.admin)
        .await
        .assert_inertia()
        .equals("santri.kedatangan.aktif", serde_json::Value::Null)
        .equals("santri.kedatangan.riwayat.0.penitipanId", PENITIPAN);
    Ok(())
}

#[laravel::test]
async fn ttp_04_jenis_dan_keterangan_kejadian_wajib_sah(app: Application) -> laravel::Result<()> {
    let siap = siapkan_penitipan_diambil(&app).await?;

    catat(&app, &siap.admin, ["dicuri", "Hilang di loker."])
        .await
        .assert_invalid(&["jenis"]);
    catat(&app, &siap.admin, ["hilang", "   "])
        .await
        .assert_invalid(&["keterangan"]);
    catat(&app, &siap.admin, ["hilang", &"a".repeat(501)])
        .await
        .assert_invalid(&["keterangan"]);

    assert_eq!(jumlah_kejadian().await?, Some(0));
    Ok(())
}

#[laravel::test]
async fn auth_04_dpd_tidak_bisa_mencatat_kejadian_penitipan(
    app: Application,
) -> laravel::Result<()> {
    siapkan_penitipan_diambil(&app).await?;
    let dpd = Pengguna::first_where(Pengguna::username.eq("dpd.malang")).await?;
    let dpd = dpd.or_abort(404)?;

    app.get(format!("/penitipan/{PENITIPAN}/kejadian"))
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    catat(&app, &dpd, ["hilang", "Hilang."])
        .await
        .assert_forbidden();

    assert_eq!(jumlah_kejadian().await?, Some(0));
    Ok(())
}

#[laravel::test]
async fn ttp_04_penitipan_yang_tidak_ada_404(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    catat(&app, &siap.admin, ["hilang", "Hilang."])
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn ttp_04_database_menolak_jenis_kejadian_lain(app: Application) -> laravel::Result<()> {
    let siap = siapkan_penitipan_diambil(&app).await?;
    let oleh = siap.admin.id.to_string();

    let hasil = db::query!(
        "INSERT INTO kejadian_penitipan (id, penitipan_id, jenis, keterangan, dicatat_oleh,
                                         dicatat_at, created_at, updated_at)
         VALUES (gen_random_uuid(), {PENITIPAN}::uuid, 'dicuri', 'Keterangan.', {oleh}::uuid,
                 now(), now(), now())"
    )
    .insert()
    .await;

    assert!(hasil.is_err_and(|galat| db::is_check_violation(&galat)));
    Ok(())
}
