//! LAP-04 (D-88): Admin mengunduh Riwayat Kamar dengan pilihan halaman riwayat (KMR-02); setiap
//! ekspor tercatat tanpa nama.

use laravel::db;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};

/// Kamar putra A-01 tempat santri contoh masuk 13-12-2026 08:15 WIB.
const A01: &str = "0193f3a0-0000-7000-8000-000000000701";

async fn santri_masuk(app: &Application) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let nama = "diterima_dengan_penitipan_dan_jenis_barang_alias";
    let satu = contoh_bernama("scan_masuk", nama)?;
    jalankan(app, &siap, &satu).await?.assert_ok();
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

#[laravel::test]
async fn lap_04_admin_mengunduh_rentang_dan_ekspor_tercatat(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    app.get(format!(
        "/kamar/{A01}/riwayat/ekspor?mode=rentang&dari=2026-12-13&sampai=2026-12-13"
    ))
    .acting_as(&siap.admin)
    .await
    .assert_ok()
    .assert_download("riwayat-kamar-A-01-2026-12-13..2026-12-13.xlsx");

    let alasan = format!("riwayat_kamar kamar={A01} 2026-12-13..2026-12-13");
    assert_eq!(alasan_log().await?, [alasan]);
    Ok(())
}

#[laravel::test]
async fn lap_04_pilihan_tidak_sah_kembali_dengan_pesan_tanpa_log(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;
    let halaman = format!("/kamar/{A01}/riwayat");

    app.get(format!(
        "{halaman}/ekspor?mode=rentang&dari=2026-12-13&sampai=2026-12-01"
    ))
    .from(&halaman)
    .acting_as(&siap.admin)
    .await
    .assert_redirect_to(&halaman)
    .assert_session_has("galat", "Tanggal sampai tidak boleh sebelum tanggal dari.");

    assert!(alasan_log().await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn auth_04_dpd_tidak_bisa_mengunduh_riwayat_kamar(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;

    app.get(format!("/kamar/{A01}/riwayat/ekspor"))
        .acting_as(&dpd_malang().await?)
        .await
        .assert_forbidden();
    Ok(())
}
