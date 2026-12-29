//! IMP-04 s.d. IMP-06 (D-70): Admin menyimpan baris terbaca menjadi santri. Hasil per baris
//! lembar sintetis: lihat fixtures/impor/README.md.

use laravel::db::{self, AnyRow};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;
use app::features::akun::use_cases::JenisAkun;
use app::features::wilayah::domain::KodeWilayah;

use crate::bantuan::{buat_akun, siapkan_kabkota};
use crate::impor::{admin_mengunggah_lembar, id_batch};
use crate::pencocokan_kabkota::id_untuk;

/// Kabupaten Malang, Kabupaten Blitar, Kota Batu, dan kecamatan NIK Ahmad dan Dewi (350701).
async fn siapkan_wilayah() -> laravel::Result<()> {
    siapkan_kabkota().await?;
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at) VALUES
         ('3505', 'Kabupaten Blitar', 'kabkota', '35', now(), now()),
         ('3579', 'Kota Batu', 'kabkota', '35', now(), now()),
         ('350701', 'Donomulyo', 'kecamatan', '3507', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn simpan(app: &Application, oleh: &Pengguna, batch: &str) -> TestResponse {
    app.post(format!("/impor/{batch}/simpan"))
        .from(&format!("/impor/{batch}"))
        .acting_as(oleh)
        .form(Vec::<(&str, String)>::new())
        .await
}

/// Lembar terbaca dan KAB MALNG sudah diputuskan Admin, jadi antrean kab/kota kosong.
pub async fn admin_siap_menyimpan(app: &Application) -> laravel::Result<(Pengguna, String)> {
    siapkan_wilayah().await?;
    let admin = admin_mengunggah_lembar(app).await?;
    let id = id_untuk("KAB MALNG").await?;
    app.post(format!("/impor/kabkota/{id}"))
        .from("/impor/kabkota")
        .acting_as(&admin)
        .form(vec![("kode_kabkota", "3507".to_owned())])
        .await
        .assert_redirect_to("/impor/kabkota");
    Ok((admin, id_batch().await?))
}

async fn santri(nama: &str) -> laravel::Result<AnyRow> {
    let baris = db::query!(
        "SELECT s.nomor_santri::text AS nomor, s.nik::text AS nik, s.status_nik,
                s.jenis_identitas_lama, s.nomor_identitas_lama,
                s.jumlah_kedatangan_sebelumnya AS jumlah, s.perlu_cek_kedatangan,
                s.persetujuan_at IS NULL AS tanpa_persetujuan,
                d.kode_desa, d.kode_kabkota, d.berlaku_sejak::text AS sejak
         FROM santri s JOIN domisili d ON d.santri_id = s.id
         WHERE s.nama = {nama}"
    )
    .select_one()
    .await?;
    baris.ok_or_else(|| laravel::Error::msg("santri tidak tersimpan"))
}

async fn pesan_baris(nomor_baris: i32) -> laravel::Result<(String, Option<String>)> {
    let baris =
        db::query!("SELECT status, pesan FROM impor_baris WHERE nomor_baris = {nomor_baris}")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("baris tidak ada"))?;
    Ok((baris.try_get("status")?, baris.try_get("pesan")?))
}

pub async fn jumlah_santri() -> laravel::Result<Option<i64>> {
    db::query!("SELECT count(*) FROM santri").scalar().await
}

/// Kolom teks santri; kosong bila NULL.
fn teks(baris: &AnyRow, kolom: &str) -> laravel::Result<Option<String>> {
    baris.try_get(kolom)
}

async fn jumlah_log_impor_disimpan() -> laravel::Result<Option<i64>> {
    db::query!("SELECT count(*) FROM log_aktivitas WHERE aksi = 'impor_disimpan'")
        .scalar()
        .await
}

#[laravel::test]
async fn imp_04_admin_menyimpan_batch_lalu_ringkasan_tampil(
    app: Application,
) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;

    simpan(&app, &admin, &batch)
        .await
        .assert_redirect_to(format!("/impor/{batch}"))
        .assert_session_has("status", "Penyimpanan ke data santri dimulai.");

    app.get(format!("/impor/{batch}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("batch.status", "perlu_tinjau")
        .equals("batch.sedangDisimpan", false)
        .equals("batch.baru", 1)
        .equals("batch.perluCek", 5)
        .equals("batch.gagal", 4);
    assert_eq!(jumlah_log_impor_disimpan().await?, Some(1));
    Ok(())
}

#[laravel::test]
async fn imp_04_nomor_dari_tanggal_masuk_dan_kab_kota(app: Application) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;
    simpan(&app, &admin, &batch).await;

    let ahmad = santri("Ahmad Karangan").await?;
    assert_eq!(teks(&ahmad, "nomor")?.as_deref(), Some("1805013507001"));
    assert_eq!(teks(&ahmad, "kode_desa")?, None);
    assert_eq!(teks(&ahmad, "kode_kabkota")?.as_deref(), Some("3507"));
    assert_eq!(teks(&ahmad, "sejak")?.as_deref(), Some("2018-05-01"));
    let budi = santri("Budi Contoh").await?;
    assert_eq!(teks(&budi, "nomor")?.as_deref(), Some("1907013505001"));
    let siti = santri("Siti Rekaan").await?;
    assert_eq!(teks(&siti, "nomor")?, None);
    assert_eq!(teks(&siti, "sejak")?.as_deref(), Some("2026-12-12"));
    Ok(())
}

#[laravel::test]
async fn imp_06_nik_lama_atau_identitas_lama(app: Application) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;
    simpan(&app, &admin, &batch).await;

    let ahmad = santri("Ahmad Karangan").await?;
    assert_eq!(teks(&ahmad, "nik")?.as_deref(), Some("3507011203990001"));
    assert_eq!(teks(&ahmad, "status_nik")?.as_deref(), Some("valid_lokal"));
    assert!(ahmad.try_get::<bool>("tanpa_persetujuan")?);
    let gilang = santri("Gilang Karangan").await?;
    assert_eq!(teks(&gilang, "nik")?, None);
    assert_eq!(teks(&gilang, "status_nik")?.as_deref(), Some("belum_diisi"));
    assert_eq!(
        teks(&gilang, "jenis_identitas_lama")?.as_deref(),
        Some("KTP")
    );
    let nomor = teks(&gilang, "nomor_identitas_lama")?;
    assert_eq!(nomor.as_deref(), Some("3507010404050009"));
    Ok(())
}

#[laravel::test]
async fn imp_05_kedatangan_di_atas_batas_ditandai(app: Application) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;
    simpan(&app, &admin, &batch).await;

    let gilang = santri("Gilang Karangan").await?;
    assert_eq!(gilang.try_get::<Option<i32>>("jumlah")?, Some(99));
    assert!(gilang.try_get::<bool>("perlu_cek_kedatangan")?);
    let alasan = Some("kedatangan_di_atas_batas,nik_perlu_dilengkapi".to_owned());
    assert_eq!(pesan_baris(10).await?, ("perlu_cek".to_owned(), alasan));
    let kosong = Some("kabkota_kosong".to_owned());
    assert_eq!(pesan_baris(11).await?, ("gagal".to_owned(), kosong));
    Ok(())
}

#[laravel::test]
async fn imp_04_simpan_ditolak_selama_kab_kota_belum_cocok(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    let admin = admin_mengunggah_lembar(&app).await?;
    let batch = id_batch().await?;

    simpan(&app, &admin, &batch)
        .await
        .assert_session_has("galat", "Cocokkan dulu semua kab/kota batch ini.");

    assert_eq!(jumlah_santri().await?, Some(0));
    Ok(())
}

#[laravel::test]
async fn imp_04_batch_tidak_disimpan_dua_kali(app: Application) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;
    simpan(&app, &admin, &batch).await;

    simpan(&app, &admin, &batch)
        .await
        .assert_session_has("galat", "Batch ini sudah disimpan ke data santri.");

    assert_eq!(jumlah_santri().await?, Some(6));
    Ok(())
}

#[laravel::test]
async fn imp_04_dpd_tidak_boleh_menyimpan(app: Application) -> laravel::Result<()> {
    let (_, batch) = admin_siap_menyimpan(&app).await?;
    let kode_kabkota = KodeWilayah::dari("3507")?;
    let dpd = buat_akun("dpd.malang", JenisAkun::Dpd { kode_kabkota }).await?;

    simpan(&app, &dpd, &batch).await.assert_forbidden();

    assert_eq!(jumlah_santri().await?, Some(0));
    Ok(())
}
