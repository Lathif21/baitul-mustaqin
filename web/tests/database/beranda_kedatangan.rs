//! KED-05 dan D-68 (D-86): peringatan 6 minggu di beranda Admin, serta jumlah santri di pondok
//! dan izin aktif dalam cakupan pengguna, setelah pos mengirim aksi contoh.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};
use crate::pendaftaran_santri::buat_dpd;

/// Santri sintetis di contoh aksi pos (`fixtures/aksi/`), berdomisili di Kab. Malang (3507).
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";
/// Masuk 13 Desember 2026 pukul 08.15 WIB: 6 minggu jatuh pada 24 Januari 2027.
const MASUK: [&str; 2] = [
    "scan_masuk",
    "diterima_dengan_penitipan_dan_jenis_barang_alias",
];
const KELUAR: [&str; 2] = [
    "scan_keluar",
    "keluar_sebelum_seminggu_dengan_alasan_diterima",
];
/// Ditolak, sehingga izin santri contoh tetap aktif sampai 10 Januari 2027 00.00 WIB.
const DITOLAK: [&str; 2] = ["scan_masuk", "kamar_tidak_sesuai"];

async fn kirim_contoh(app: &Application, contoh: [&str; 2]) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let satu = contoh_bernama(contoh[0], contoh[1])?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(siap)
}

async fn beranda_pada(
    app: &Application,
    pengguna: &Pengguna,
    waktu: &str,
) -> laravel::Result<TestResponse> {
    app.travel_to(waktu.parse::<Timestamp>()?);
    Ok(app.get("/").acting_as(pengguna).await)
}

async fn buat_dpd_kota_malang() -> laravel::Result<Pengguna> {
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES ('3573', 'Kota Malang', 'kabkota', '35', now(), now())"
    )
    .insert()
    .await?;
    buat_dpd("dpd.kota", "3573").await
}

#[laravel::test]
async fn ked_05_admin_melihat_santri_yang_besok_mencapai_enam_minggu(
    app: Application,
) -> laravel::Result<()> {
    let siap = kirim_contoh(&app, MASUK).await?;

    let jawaban = beranda_pada(&app, &siap.admin, "2027-01-23T03:00:00Z").await?;

    jawaban
        .assert_inertia()
        .has_count("peringatanEnamMinggu", 1)
        .scope("peringatanEnamMinggu.0", |baris| {
            baris
                .equals("santriId", SANTRI)
                .equals("nomor", Value::Null)
                .equals("nama", "Santri Uji")
                .equals("kamar", "A-01")
                .equals("waktuMasuk", "2026-12-13T01:15:00Z")
                .equals("peringatan", "besok")
                .equals("lewatHari", 0)
        });
    Ok(())
}

#[laravel::test]
async fn ked_05_hari_yang_terlewat_dihitung_per_tanggal_wib(
    app: Application,
) -> laravel::Result<()> {
    let siap = kirim_contoh(&app, MASUK).await?;

    // 25 Januari 2027 pukul 17.30 UTC = 26 Januari 00.30 WIB.
    let jawaban = beranda_pada(&app, &siap.admin, "2027-01-25T17:30:00Z").await?;

    jawaban
        .assert_inertia()
        .equals("peringatanEnamMinggu.0.peringatan", "sudah")
        .equals("peringatanEnamMinggu.0.lewatHari", 2);
    Ok(())
}

#[laravel::test]
async fn ked_05_belum_ada_peringatan_sebelum_h_1(app: Application) -> laravel::Result<()> {
    let siap = kirim_contoh(&app, MASUK).await?;

    let jawaban = beranda_pada(&app, &siap.admin, "2027-01-22T16:59:00Z").await?;

    jawaban
        .assert_inertia()
        .has_count("peringatanEnamMinggu", 0);
    Ok(())
}

#[laravel::test]
async fn ked_05_santri_yang_sudah_keluar_tidak_diperingatkan(
    app: Application,
) -> laravel::Result<()> {
    let siap = kirim_contoh(&app, KELUAR).await?;

    let jawaban = beranda_pada(&app, &siap.admin, "2027-03-01T03:00:00Z").await?;

    jawaban
        .assert_inertia()
        .has_count("peringatanEnamMinggu", 0)
        .equals("pondok.sedangDiPondok", 0);
    Ok(())
}

#[laravel::test]
async fn ked_05_dpd_tidak_menerima_peringatan(app: Application) -> laravel::Result<()> {
    kirim_contoh(&app, MASUK).await?;
    let dpd = Pengguna::query()
        .filter(Pengguna::username.eq("dpd.malang"))
        .first_or_fail()
        .await?;

    let jawaban = beranda_pada(&app, &dpd, "2027-01-26T03:00:00Z").await?;

    jawaban
        .assert_inertia()
        .equals("peringatanEnamMinggu", Value::Null)
        .equals("pondok.sedangDiPondok", 1);
    Ok(())
}

#[laravel::test]
async fn d_68_santri_di_pondok_dihitung_dalam_cakupan_dpd(app: Application) -> laravel::Result<()> {
    kirim_contoh(&app, MASUK).await?;
    let dpd_lain = buat_dpd_kota_malang().await?;

    let jawaban = beranda_pada(&app, &dpd_lain, "2026-12-13T03:00:00Z").await?;

    jawaban
        .assert_inertia()
        .equals("pondok.sedangDiPondok", 0)
        .equals("pondok.izinAktif", 0);
    Ok(())
}

#[laravel::test]
async fn d_68_izin_aktif_dihitung_sampai_kedaluwarsa(app: Application) -> laravel::Result<()> {
    let siap = kirim_contoh(&app, DITOLAK).await?;

    let sebelum = beranda_pada(&app, &siap.admin, "2027-01-09T16:59:00Z").await?;
    let sesudah = beranda_pada(&app, &siap.admin, "2027-01-09T17:00:00Z").await?;

    sebelum.assert_inertia().equals("pondok.izinAktif", 1);
    sesudah.assert_inertia().equals("pondok.izinAktif", 0);
    Ok(())
}
