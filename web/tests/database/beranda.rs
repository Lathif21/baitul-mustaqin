//! D-68: ringkasan beranda dalam cakupan pengguna dan saringan "belum lengkap" di daftar santri.

use laravel::db;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, pagi_ini, siapkan_wilayah};

/// Admin yang mendaftarkan satu santri baru di Tulungrejo (Kec. Donomulyo, Kab. Malang) pada
/// 6 Desember 2026, ditambah satu santri data lama dari impor di Kota Malang, tanpa foto dan NIK.
async fn santri_baru_dan_data_lama(app: &Application) -> laravel::Result<Pengguna> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    isi_kedatangan_semua().await?;
    santri_data_lama(&admin, "baru").await?;
    Ok(admin)
}

/// Santri baru dianggap lengkap: foto dan NIK ada, kedatangan sebelumnya diisi.
async fn isi_kedatangan_semua() -> laravel::Result<()> {
    db::query!("UPDATE santri SET jumlah_kedatangan_sebelumnya = 0")
        .update()
        .await?;
    Ok(())
}

/// Dibuat oleh impor pada hari yang sama dengan santri baru, agar hanya asalnya yang berbeda.
/// Status baris impor `baru` atau `perlu_cek`: keduanya membuat santri (D-70).
async fn santri_data_lama(admin: &Pengguna, status: &str) -> laravel::Result<()> {
    let santri_id: Option<String> = db::query!(
        "WITH s AS (
            INSERT INTO santri (id, nama, jenis_kelamin, status_nik, created_at, updated_at)
            VALUES (gen_random_uuid(), 'Santri Lama Sintetis', 'L', 'belum_diisi',
                    '2026-12-06T04:00:00Z', now())
            RETURNING id)
         INSERT INTO domisili (id, santri_id, kode_desa, kode_kabkota, berlaku_sejak, created_at,
                               updated_at)
         SELECT gen_random_uuid(), id, '3573011001', '3573', DATE '2020-01-01', now(), now()
         FROM s RETURNING santri_id::text"
    )
    .scalar()
    .await?;
    let santri_id = santri_id.ok_or_else(|| laravel::Error::msg("santri lama tidak tersimpan"))?;
    tautkan_ke_impor(&santri_id, admin, status).await
}

async fn tautkan_ke_impor(santri_id: &str, admin: &Pengguna, status: &str) -> laravel::Result<()> {
    let oleh = admin.id.to_string();
    db::query!(
        "WITH b AS (
            INSERT INTO impor_batch (id, nama_file, oleh, status, created_at, updated_at)
            VALUES (gen_random_uuid(), 'data-lama.xlsx', {oleh}::uuid, 'selesai', now(), now())
            RETURNING id)
         INSERT INTO impor_baris (id, batch_id, nomor_baris, status, santri_id, created_at,
                                  updated_at)
         SELECT gen_random_uuid(), b.id, 1, {status}, {santri_id}::uuid, now(), now() FROM b"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test]
async fn d_68_admin_melihat_semua_santri_dan_pendaftaran_tanpa_data_lama(
    app: Application,
) -> laravel::Result<()> {
    let admin = santri_baru_dan_data_lama(&app).await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Beranda")
        .equals("ringkasan.total", 2)
        .equals("ringkasan.putra", 2)
        .equals("ringkasan.belumLengkap", 1)
        .equals("ringkasan.bulanIni", 1)
        .equals("ringkasan.grafik.tahun", 2026)
        .equals("ringkasan.grafik.perBulan.11", 1)
        .equals("ringkasan.sebaran.tingkat", "kabkota")
        .has_count("ringkasan.sebaran.wilayah", 2)
        .has_count("ringkasan.santriBaru", 1)
        .equals("ringkasan.santriBaru.0.nomor", "2612063507001")
        .has("aktivitas.0.aksi");
    Ok(())
}

#[laravel::test]
async fn d_68_dpd_hanya_melihat_wilayahnya_per_kecamatan_tanpa_aktivitas(
    app: Application,
) -> laravel::Result<()> {
    santri_baru_dan_data_lama(&app).await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;

    app.get("/")
        .acting_as(&malang)
        .await
        .assert_inertia()
        .equals("ringkasan.total", 1)
        .equals("ringkasan.belumLengkap", 0)
        .equals("ringkasan.sebaran.tingkat", "kecamatan")
        .equals("ringkasan.sebaran.wilayah.0.nama", "Donomulyo")
        .equals("aktivitas", Value::Null);
    Ok(())
}

#[laravel::test]
async fn d_68_santri_yang_dihapus_lunak_tidak_dihitung(app: Application) -> laravel::Result<()> {
    let admin = santri_baru_dan_data_lama(&app).await?;
    db::query!("UPDATE santri SET deleted_at = now() WHERE nomor_santri IS NOT NULL")
        .update()
        .await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("ringkasan.total", 1)
        .equals("ringkasan.bulanIni", 0)
        .has_count("ringkasan.santriBaru", 0);
    Ok(())
}

#[laravel::test]
async fn d_68_tahun_grafik_di_luar_pilihan_memakai_tahun_ini(
    app: Application,
) -> laravel::Result<()> {
    let admin = santri_baru_dan_data_lama(&app).await?;

    app.get("/?tahun=2020")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("ringkasan.grafik.tahun", 2026)
        .has_count("ringkasan.grafik.pilihanTahun", 1);
    Ok(())
}

#[laravel::test]
async fn d_68_daftar_santri_disaring_belum_lengkap(app: Application) -> laravel::Result<()> {
    let admin = santri_baru_dan_data_lama(&app).await?;

    app.get("/santri?belum_lengkap=true")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("santri/Daftar")
        .has_count("daftar.santri", 1)
        .equals("daftar.santri.0.nama", "Santri Lama Sintetis")
        .equals("daftar.saringan", "belum_lengkap");
    Ok(())
}

#[laravel::test]
async fn d_68_santri_impor_yang_perlu_dicek_bukan_santri_baru(
    app: Application,
) -> laravel::Result<()> {
    let admin = santri_baru_dan_data_lama(&app).await?;
    santri_data_lama(&admin, "perlu_cek").await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("ringkasan.total", 3)
        .equals("ringkasan.bulanIni", 1)
        .equals("ringkasan.grafik.perBulan.11", 1)
        .has_count("ringkasan.santriBaru", 1);
    Ok(())
}
