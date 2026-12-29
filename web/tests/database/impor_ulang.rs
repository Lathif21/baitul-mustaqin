//! IMP-07 dan PRIV-05 (D-71): impor ulang file yang sama tidak membuat santri ganda; data mentah
//! dihapus saat batch selesai disimpan.

use laravel::db;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::impor::unggah_lembar;
use crate::simpan_impor::{admin_siap_menyimpan, jumlah_santri, simpan};

/// Batch terbaru; waktu uji tetap, jadi urutan memakai UUIDv7.
async fn batch_terbaru() -> laravel::Result<String> {
    let id: Option<String> =
        db::query!("SELECT id::text FROM impor_batch ORDER BY created_at DESC, id DESC LIMIT 1")
            .scalar()
            .await?;
    id.ok_or_else(|| laravel::Error::msg("batch tidak tersimpan"))
}

/// Batch pertama disimpan, lalu file yang sama diunggah dan disimpan lagi.
async fn impor_dua_kali(app: &Application) -> laravel::Result<(Pengguna, String)> {
    let (admin, pertama) = admin_siap_menyimpan(app).await?;
    simpan(app, &admin, &pertama).await;
    unggah_lembar(app, &admin).await;
    let kedua = batch_terbaru().await?;
    simpan(app, &admin, &kedua).await;
    Ok((admin, kedua))
}

async fn tempat_lahir(nama: &str) -> laravel::Result<Option<String>> {
    let tempat: Option<Option<String>> =
        db::query!("SELECT tempat_lahir FROM santri WHERE nama = {nama}")
            .scalar()
            .await?;
    Ok(tempat.flatten())
}

#[laravel::test]
async fn imp_07_impor_ulang_tidak_membuat_santri_ganda(app: Application) -> laravel::Result<()> {
    let (admin, kedua) = impor_dua_kali(&app).await?;

    assert_eq!(jumlah_santri().await?, Some(6));
    app.get(format!("/impor/{kedua}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("batch.baru", 0)
        .equals("batch.diperbarui", 6)
        .equals("batch.perluCek", 0)
        .equals("batch.gagal", 4);
    Ok(())
}

#[laravel::test]
async fn imp_07_isian_yang_sudah_diubah_tidak_ditimpa(app: Application) -> laravel::Result<()> {
    let (admin, pertama) = admin_siap_menyimpan(&app).await?;
    simpan(&app, &admin, &pertama).await;
    db::query!("UPDATE santri SET tempat_lahir = 'Kepanjen' WHERE nama = 'Ahmad Karangan'")
        .update()
        .await?;

    unggah_lembar(&app, &admin).await;
    simpan(&app, &admin, &batch_terbaru().await?).await;

    assert_eq!(
        tempat_lahir("Ahmad Karangan").await?.as_deref(),
        Some("Kepanjen")
    );
    Ok(())
}

#[laravel::test]
async fn priv_05_data_mentah_dihapus_saat_batch_selesai(app: Application) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;

    simpan(&app, &admin, &batch).await;

    let tersisa: Option<i64> = db::query!(
        "SELECT count(*) FROM impor_baris
         WHERE batch_id = {batch}::uuid AND data_mentah IS NOT NULL"
    )
    .scalar()
    .await?;
    assert_eq!(tersisa, Some(0));
    Ok(())
}

#[laravel::test]
async fn imp_07_santri_perlu_dicek_tampil_dengan_tautan_profil(
    app: Application,
) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;
    simpan(&app, &admin, &batch).await;
    let budi: Option<String> = db::query!("SELECT id::text FROM santri WHERE nama = 'Budi Contoh'")
        .scalar()
        .await?;

    app.get(format!("/impor/{batch}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("barisPerluCek.0.nomorBaris", 2)
        .equals("barisPerluCek.0.alasan.0", "nik_perlu_dilengkapi")
        .equals("barisPerluCek.0.santriId", budi.unwrap_or_default());
    Ok(())
}

async fn id_santri_bernama(nama: &str) -> laravel::Result<String> {
    let id: Option<String> =
        db::query!("SELECT id::text FROM santri WHERE nama = {nama} AND deleted_at IS NULL")
            .scalar()
            .await?;
    id.ok_or_else(|| laravel::Error::msg("santri tidak ditemukan"))
}

async fn jumlah_kunci_dihapus() -> laravel::Result<Option<i64>> {
    db::query!("SELECT count(*) FROM kunci_santri_dihapus")
        .scalar()
        .await
}

/// Impor pertama, Admin menghapus data pribadi satu santri, lalu file yang sama diimpor lagi.
async fn impor_ulang_setelah_hapus(app: &Application) -> laravel::Result<(Pengguna, String)> {
    let (admin, pertama) = admin_siap_menyimpan(app).await?;
    simpan(app, &admin, &pertama).await;
    let santri = id_santri_bernama("Ahmad Karangan").await?;
    let url = format!("/santri/{santri}/hapus");
    app.post(&url)
        .from(&url)
        .acting_as(&admin)
        .await
        .assert_redirect();
    unggah_lembar(app, &admin).await;
    let kedua = batch_terbaru().await?;
    simpan(app, &admin, &kedua).await;
    Ok((admin, kedua))
}

#[laravel::test]
async fn d_103_impor_ulang_tidak_membuat_kembali_santri_yang_dihapus(
    app: Application,
) -> laravel::Result<()> {
    let (admin, kedua) = impor_ulang_setelah_hapus(&app).await?;

    // Baris santri yang dihapus tetap ada (dihapus lunak); tidak ada santri baru.
    assert_eq!(jumlah_santri().await?, Some(6));
    assert!(id_santri_bernama("Ahmad Karangan").await.is_err());
    app.get(format!("/impor/{kedua}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("batch.baru", 0)
        .equals("batch.diperbarui", 5)
        .equals("batch.gagal", 5);
    Ok(())
}

#[laravel::test]
async fn d_103_hanya_sidik_tanpa_identitas_yang_disimpan(app: Application) -> laravel::Result<()> {
    impor_ulang_setelah_hapus(&app).await?;

    assert_eq!(jumlah_kunci_dihapus().await?, Some(1));
    let alasan: Option<i64> =
        db::query!("SELECT count(*) FROM impor_baris WHERE pesan = 'data_pribadi_dihapus'")
            .scalar()
            .await?;
    assert_eq!(alasan, Some(1));
    Ok(())
}
