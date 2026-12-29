//! LAP-01 s.d. LAP-03 (D-88): halaman laporan dan unduhan Laporan Pusat, Daerah dan Penitipan.
//! Setiap ekspor tercatat dengan nama laporan dan filter, tanpa nama santri (PRIV-01).

use laravel::db;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};

/// Satu santri dari 3507 masuk 13-12-2026 08:15 WIB dengan penitipan di loker PA-901.
async fn santri_masuk(app: &Application) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let nama = "diterima_dengan_penitipan_dan_jenis_barang_alias";
    let satu = contoh_bernama("scan_masuk", nama)?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES ('3573', 'Kota Malang', 'kabkota', '35', now(), now())"
    )
    .insert()
    .await?;
    Ok(siap)
}

async fn alasan_log() -> laravel::Result<Vec<String>> {
    let baris = db::query!(
        "SELECT alasan FROM log_aktivitas WHERE aksi = 'laporan_diekspor' ORDER BY waktu"
    )
    .select()
    .await?;
    baris.iter().map(|satu| satu.try_get("alasan")).collect()
}

async fn dpd_malang() -> laravel::Result<Pengguna> {
    Pengguna::query()
        .filter(Pengguna::username.eq("dpd.malang"))
        .first_or_fail()
        .await
}

const MINGGU_INI: &str = "periode=mingguan&tanggal=2026-12-10";

#[laravel::test]
async fn lap_01_admin_mengunduh_laporan_pusat_mingguan(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    app.get(format!("/laporan/pusat?{MINGGU_INI}"))
        .acting_as(&siap.admin)
        .await
        .assert_ok()
        .assert_download("laporan-pusat-2026-12-07..2026-12-13.xlsx");

    assert_eq!(
        alasan_log().await?,
        ["laporan_pusat 2026-12-07..2026-12-13"]
    );
    Ok(())
}

#[laravel::test]
async fn lap_01_tanpa_periode_kembali_dengan_pesan_tanpa_log(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    app.get("/laporan/pusat?periode=bulanan&bulan=2026-13")
        .from("/laporan")
        .acting_as(&siap.admin)
        .await
        .assert_redirect_to("/laporan")
        .assert_session_has("galat", "Pilih minggu atau bulan laporan dengan benar.");

    assert!(alasan_log().await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn auth_04_dpd_tidak_bisa_mengunduh_laporan_pusat_dan_penitipan(
    app: Application,
) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    let dpd = dpd_malang().await?;

    let pusat = app.get(format!("/laporan/pusat?{MINGGU_INI}"));
    pusat.acting_as(&dpd).await.assert_forbidden();
    app.get("/laporan/penitipan")
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn lap_02_admin_mengunduh_beberapa_kabkota_dalam_periode(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    app.get("/laporan/daerah?kabkota=3573,3507&periode=bulanan&bulan=2026-12")
        .acting_as(&siap.admin)
        .await
        .assert_ok()
        .assert_download("laporan-daerah-3507-3573-2026-12-01..2026-12-31.xlsx");

    let alasan = "laporan_daerah kabkota=3507,3573 2026-12-01..2026-12-31";
    assert_eq!(alasan_log().await?, [alasan]);
    Ok(())
}

#[laravel::test]
async fn lap_02_dpd_mengunduh_kabkotanya_tanpa_periode(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;

    app.get("/laporan/daerah?kabkota=3507")
        .acting_as(&dpd_malang().await?)
        .await
        .assert_ok()
        .assert_download("laporan-daerah-3507-semua.xlsx");

    assert_eq!(
        alasan_log().await?,
        ["laporan_daerah kabkota=3507 tanpa_rentang"]
    );
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_tidak_bisa_mengunduh_kabkota_lain(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;

    app.get("/laporan/daerah?kabkota=3507,3573")
        .acting_as(&dpd_malang().await?)
        .await
        .assert_not_found();

    assert!(alasan_log().await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn lap_02_tanpa_kabkota_kembali_dengan_pesan(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    app.get("/laporan/daerah?kabkota=35")
        .from("/laporan")
        .acting_as(&siap.admin)
        .await
        .assert_redirect_to("/laporan")
        .assert_session_has("galat", "Pilih minimal satu kab/kota.");
    Ok(())
}

#[laravel::test]
async fn lap_03_admin_mengunduh_status_loker_dan_riwayat_penitipan(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    let status = app.get("/laporan/penitipan").acting_as(&siap.admin).await;
    status
        .assert_ok()
        .assert_download("laporan-penitipan-status-loker.xlsx");
    app.get(format!("/laporan/penitipan?{MINGGU_INI}"))
        .acting_as(&siap.admin)
        .await
        .assert_ok()
        .assert_download("laporan-penitipan-2026-12-07..2026-12-13.xlsx");

    let dicatat = [
        "laporan_penitipan tanpa_rentang",
        "laporan_penitipan 2026-12-07..2026-12-13",
    ];
    assert_eq!(alasan_log().await?, dicatat);
    Ok(())
}

#[laravel::test]
async fn lap_02_halaman_laporan_dpd_hanya_berisi_kabkotanya(
    app: Application,
) -> laravel::Result<()> {
    santri_masuk(&app).await?;

    let halaman = app.get("/laporan").acting_as(&dpd_malang().await?).await;
    halaman
        .assert_inertia()
        .component("laporan/Index")
        .has_count("kabkota", 1)
        .equals("kabkota.0.kode", "3507")
        .equals("kabkotaTetap", true)
        .equals("hariIni", "2026-12-13");
    Ok(())
}

#[laravel::test]
async fn lap_01_halaman_laporan_admin_berisi_semua_kabkota(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    let halaman = app.get("/laporan").acting_as(&siap.admin).await;
    halaman
        .assert_inertia()
        .has_count("kabkota", 2)
        .equals("kabkota.0.nama", "Kabupaten Malang")
        .equals("kabkotaTetap", false);
    Ok(())
}
