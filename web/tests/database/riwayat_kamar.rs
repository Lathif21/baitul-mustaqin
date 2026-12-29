//! KMR-02: Admin melihat siapa yang menempati kamar pada waktu tertentu atau dalam rentang tanggal
//! WIB. Data kedatangan berasal dari contoh aksi pos di `fixtures/aksi/`.

use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};

/// Kamar putra A-01 tempat santri contoh masuk, dan kamar putri B-01 yang kosong.
const A01: &str = "0193f3a0-0000-7000-8000-000000000701";
const B01: &str = "0193f3a0-0000-7000-8000-000000000702";
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";

/// Santri contoh masuk A-01 pada 13-12-2026 08:15 WIB dan masih di pondok; jam 09:30 WIB.
async fn santri_masuk(app: &Application) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let nama = "diterima_dengan_penitipan_dan_jenis_barang_alias";
    let satu = contoh_bernama("scan_masuk", nama)?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(siap)
}

/// Santri contoh masuk A-01 pada 10-12-2026 08:00 WIB dan keluar 13-12-2026 sekitar 08:15 WIB.
async fn santri_keluar(app: &Application) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let nama = "keluar_sebelum_seminggu_dengan_alasan_diterima";
    let satu = contoh_bernama("scan_keluar", nama)?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(siap)
}

/// Halaman riwayat yang dibuka Admin; `jalur` berisi ID kamar dan query-nya.
async fn riwayat(app: &Application, siap: &Siap, jalur: &str) -> AssertablePage {
    let halaman = app
        .get(format!("/kamar/{jalur}"))
        .acting_as(&siap.admin)
        .await
        .assert_inertia();
    halaman.component("kamar/Riwayat");
    halaman
}

fn pada_waktu(kamar: &str, waktu: &str) -> String {
    format!("{kamar}/riwayat?mode=waktu&waktu={waktu}")
}

fn dalam_rentang(kamar: &str, dari: &str, sampai: &str) -> String {
    format!("{kamar}/riwayat?mode=rentang&dari={dari}&sampai={sampai}")
}

#[laravel::test]
async fn kmr_02_waktu_sebelum_masuk_tidak_ada_penghuni(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    riwayat(&app, &siap, &pada_waktu(A01, "2026-12-13T08:14"))
        .await
        .has_count("penghuni", 0)
        .equals("galat", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn kmr_02_santri_tampil_sejak_menit_masuk_dengan_kolom_ringkas(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    riwayat(&app, &siap, &pada_waktu(A01, "2026-12-13T08:15"))
        .await
        .equals("kamar.id", A01)
        .equals("kamar.nomor", "A-01")
        .has_count("penghuni", 1)
        .scope("penghuni.0", |penghuni| {
            penghuni
                .equals("kedatanganId", "0193f3a0-0000-7000-8000-000000000a01")
                .equals("santriId", SANTRI)
                .equals("nomor", serde_json::Value::Null)
                .equals("nama", "Santri Uji")
                .equals("kabkota", "Kabupaten Malang")
                .equals("waktuMasuk", "2026-12-13T01:15:00Z")
                .equals("waktuKeluar", serde_json::Value::Null)
        });
    Ok(())
}

#[laravel::test]
async fn kmr_02_tanpa_pilihan_memakai_waktu_sekarang(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    riwayat(&app, &siap, &format!("{A01}/riwayat"))
        .await
        .equals("pilihan.mode", "waktu")
        .equals("pilihan.waktu", "2026-12-13T09:30")
        .equals("pilihan.dari", serde_json::Value::Null)
        .equals("pilihan.sampai", serde_json::Value::Null)
        .has_count("penghuni", 1);
    Ok(())
}

#[laravel::test]
async fn kmr_02_santri_tidak_tampil_lagi_setelah_keluar(app: Application) -> laravel::Result<()> {
    let siap = santri_keluar(&app).await?;

    riwayat(&app, &siap, &pada_waktu(A01, "2026-12-13T08:14"))
        .await
        .has_count("penghuni", 1);
    riwayat(&app, &siap, &pada_waktu(A01, "2026-12-13T08:16"))
        .await
        .has_count("penghuni", 0);
    Ok(())
}

#[laravel::test]
async fn kmr_02_rentang_yang_beririsan_dengan_kedatangan_menampilkan_santri(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_keluar(&app).await?;

    riwayat(&app, &siap, &dalam_rentang(A01, "2026-12-01", "2026-12-10"))
        .await
        .has_count("penghuni", 1)
        .equals("penghuni.0.waktuMasuk", "2026-12-10T01:00:00Z");
    riwayat(&app, &siap, &dalam_rentang(A01, "2026-12-13", "2026-12-13"))
        .await
        .equals("pilihan.mode", "rentang")
        .equals("pilihan.dari", "2026-12-13")
        .equals("pilihan.sampai", "2026-12-13")
        .has_count("penghuni", 1);
    Ok(())
}

#[laravel::test]
async fn kmr_02_rentang_sesudah_keluar_tidak_ada_penghuni(app: Application) -> laravel::Result<()> {
    let siap = santri_keluar(&app).await?;

    riwayat(&app, &siap, &dalam_rentang(A01, "2026-12-14", "2026-12-20"))
        .await
        .has_count("penghuni", 0)
        .equals("galat", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn kmr_02_kamar_lain_tidak_menampilkan_santri(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    riwayat(&app, &siap, &pada_waktu(B01, "2026-12-13T09:00"))
        .await
        .equals("kamar.nomor", "B-01")
        .has_count("penghuni", 0);
    Ok(())
}

#[laravel::test]
async fn kmr_02_santri_yang_dihapus_tidak_tampil(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;
    db::query!("UPDATE santri SET deleted_at = now() WHERE id = {SANTRI}::uuid")
        .update()
        .await?;

    riwayat(&app, &siap, &pada_waktu(A01, "2026-12-13T09:00"))
        .await
        .has_count("penghuni", 0);
    Ok(())
}

#[laravel::test]
async fn kmr_02_tanggal_sampai_sebelum_dari_menampilkan_galat(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_keluar(&app).await?;

    riwayat(&app, &siap, &dalam_rentang(A01, "2026-12-13", "2026-12-10"))
        .await
        .has_count("penghuni", 0)
        .equals("galat", "Tanggal sampai tidak boleh sebelum tanggal dari.");
    Ok(())
}

#[laravel::test]
async fn kmr_02_rentang_lebih_dari_31_hari_menampilkan_galat(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_keluar(&app).await?;

    riwayat(&app, &siap, &dalam_rentang(A01, "2026-11-01", "2026-12-13"))
        .await
        .has_count("penghuni", 0)
        .equals("galat", "Rentang paling panjang 31 hari.");
    Ok(())
}

#[laravel::test]
async fn kmr_02_waktu_yang_tidak_terbaca_menampilkan_galat(
    app: Application,
) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;

    riwayat(&app, &siap, &pada_waktu(A01, "13-12-2026"))
        .await
        .has_count("penghuni", 0)
        .equals("galat", "Isi waktu dengan benar.");
    riwayat(&app, &siap, &dalam_rentang(A01, "2026-12-01", "kemarin"))
        .await
        .has_count("penghuni", 0)
        .equals("galat", "Isi waktu dengan benar.");
    Ok(())
}

#[laravel::test]
async fn kmr_02_dpd_tidak_bisa_membuka_riwayat_kamar(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    let dpd = Pengguna::first_where(Pengguna::username.eq("dpd.malang")).await?;
    let dpd = dpd.or_abort(404)?;

    app.get(format!("/kamar/{A01}/riwayat"))
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn kmr_02_kamar_yang_tidak_ada_tidak_ditemukan(app: Application) -> laravel::Result<()> {
    let siap = santri_masuk(&app).await?;
    let id = laravel::str::uuid7();

    app.get(format!("/kamar/{id}/riwayat"))
        .acting_as(&siap.admin)
        .await
        .assert_not_found();
    Ok(())
}
