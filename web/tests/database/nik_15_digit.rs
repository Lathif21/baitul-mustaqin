//! NIK lama 15 digit diterima dengan struktur yang sama dan berstatus valid_lokal (NIK-01, D-81).

use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{pagi_ini, siapkan_wilayah};

/// NIK sintetis 15 digit: laki-laki lahir 12-03-1999 di kecamatan Donomulyo (350701).
const NIK_15: &str = "350701120399001";

fn isian(nik: &str) -> Vec<(&'static str, String)> {
    [
        ("nama", "Ahmad Sintetis"),
        ("jenis_kelamin", "L"),
        ("tempat_lahir", "Malang"),
        ("tanggal_lahir", "1999-03-12"),
        ("nik", nik),
        ("no_hp", "0812-3456-7890"),
        ("rt", "1"),
        ("rw", "2"),
        ("kode_desa", "3507012001"),
        ("persetujuan", "1"),
    ]
    .map(|(k, v)| (k, v.to_owned()))
    .to_vec()
}

async fn is_nik_tersimpan(nik: &str) -> bool {
    db::transaction(async |_| {
        db::query!(
            "INSERT INTO santri (id, nama, jenis_kelamin, nik, status_nik, created_at, updated_at)
             VALUES (gen_random_uuid(), 'Santri Sintetis', 'L', {nik}, 'valid_lokal', now(), now())"
        )
        .insert()
        .await
    })
    .await
    .is_ok()
}

/// NIK apa adanya (tanpa spasi pengisi) dan status NIK santri satu-satunya.
async fn nik_tersimpan() -> laravel::Result<(String, String)> {
    let baris = db::query!("SELECT nik::text AS nik, status_nik FROM santri")
        .select_one()
        .await?
        .ok_or_else(|| laravel::Error::msg("santri tidak tersimpan"))?;
    Ok((baris.try_get("nik")?, baris.try_get("status_nik")?))
}

#[laravel::test]
async fn nik_01_santri_dengan_nik_15_digit_terdaftar_valid_lokal(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    app.post("/santri")
        .from("/santri/baru")
        .acting_as(&admin)
        .attach("foto", Attachment::fake_image("foto.png", 300, 400))
        .form(isian(NIK_15))
        .await
        .assert_redirect_to("/santri/baru");

    let (nik, status) = nik_tersimpan().await?;
    assert_eq!((nik.as_str(), status.as_str()), (NIK_15, "valid_lokal"));
    Ok(())
}

#[laravel::test]
async fn nik_01_database_hanya_menerima_15_atau_16_angka(_app: Application) -> laravel::Result<()> {
    assert!(is_nik_tersimpan(NIK_15).await);

    for salah in ["35070112039900", "35070112039900a"] {
        assert!(!is_nik_tersimpan(salah).await, "{salah}");
    }
    Ok(())
}
