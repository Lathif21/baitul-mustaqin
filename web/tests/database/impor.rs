use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::features::akun::infrastructure::Pengguna;
use app::features::akun::use_cases::JenisAkun;
use app::features::wilayah::domain::KodeWilayah;

use crate::bantuan::{buat_admin, buat_akun, siapkan_kabkota};

/// Lembar karangan tanpa baris judul: 2 baris terbaca, 1 baris kosong, 2 baris gagal.
const LEMBAR: &[u8] = include_bytes!("../../../fixtures/impor/data-lama-sintetis.xlsx");

/// 12 Desember 2026 pukul 10.00 WIB.
fn pagi_ini(app: &Application) -> laravel::Result<()> {
    app.travel_to("2026-12-12T03:00:00Z".parse::<Timestamp>()?);
    Ok(())
}

async fn unggah(app: &Application, oleh: &Pengguna, file: Attachment) -> TestResponse {
    app.post("/impor")
        .from("/impor")
        .acting_as(oleh)
        .attach("file", file)
        .form(Vec::<(&str, String)>::new())
        .await
}

fn lembar() -> Attachment {
    Attachment::from_data(LEMBAR.to_vec(), "data-lama.xlsx")
}

async fn id_batch() -> laravel::Result<String> {
    let id: Option<String> = db::query!("SELECT id::text FROM impor_batch")
        .scalar()
        .await?;
    id.ok_or_else(|| laravel::Error::msg("batch tidak tersimpan"))
}

async fn jumlah_baris(status: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> =
        db::query!("SELECT count(*) FROM impor_baris WHERE status = {status}")
            .scalar()
            .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn imp_01_admin_mengunggah_lalu_baris_terbaca_dan_gagal_dengan_alasan(
    app: Application,
) -> laravel::Result<()> {
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    let respons = unggah(&app, &admin, lembar()).await;
    let id = id_batch().await?;
    respons.assert_redirect_to(format!("/impor/{id}"));

    assert_eq!(jumlah_baris("terbaca").await?, 2);
    let pesan: Option<String> = db::query!(
        "SELECT string_agg(pesan, ',' ORDER BY nomor_baris) FROM impor_baris
         WHERE status = 'gagal'"
    )
    .scalar()
    .await?;
    assert_eq!(
        pesan.as_deref(),
        Some("baris_tanpa_nama,isian_ganda_tanggal_masuk")
    );
    Ok(())
}

#[laravel::test]
async fn imp_01_file_dihapus_setelah_dibaca(app: Application) -> laravel::Result<()> {
    pagi_ini(&app)?;
    let disk = storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    unggah(&app, &admin, lembar()).await;

    let masih_ada_file: Option<i64> =
        db::query!("SELECT count(*) FROM impor_batch WHERE file_path IS NOT NULL")
            .scalar()
            .await?;
    assert_eq!(masih_ada_file, Some(0));
    let sisa: Vec<String> = disk.all_files("impor-data-lama").try_collect().await?;
    assert!(sisa.is_empty());
    Ok(())
}

#[laravel::test]
async fn imp_01_halaman_kemajuan_menampilkan_hitungan_dan_alasan(
    app: Application,
) -> laravel::Result<()> {
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    unggah(&app, &admin, lembar()).await;
    let id = id_batch().await?;

    app.get(format!("/impor/{id}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("impor/Kemajuan")
        .equals("batch.namaFile", "data-lama.xlsx")
        .equals("batch.sedangDibaca", false)
        .equals("batch.jumlahBaris", 5)
        .equals("batch.terbaca", 2)
        .equals("batch.gagal", 2)
        .equals("barisGagal.0.nomorBaris", 4)
        .equals("barisGagal.0.alasan", "baris_tanpa_nama");
    Ok(())
}

#[laravel::test]
async fn imp_01_mulai_impor_tercatat_di_log_tanpa_nama_file(
    app: Application,
) -> laravel::Result<()> {
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    unggah(&app, &admin, lembar()).await;
    let id = id_batch().await?;

    let entitas: Option<String> = db::query!(
        "SELECT entitas_id::text FROM log_aktivitas
         WHERE aksi = 'impor_dimulai' AND entitas = 'impor_batch'"
    )
    .scalar()
    .await?;
    assert_eq!(entitas, Some(id));
    Ok(())
}

#[laravel::test]
async fn imp_01_file_yang_bukan_lembar_kerja_membuat_batch_gagal(
    app: Application,
) -> laravel::Result<()> {
    pagi_ini(&app)?;
    let disk = storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    let palsu = Attachment::from_data(b"bukan excel".to_vec(), "data-lama.xlsx");

    unggah(&app, &admin, palsu).await;

    let alasan: Option<String> =
        db::query!("SELECT alasan_gagal FROM impor_batch WHERE status = 'gagal'")
            .scalar()
            .await?;
    assert_eq!(alasan.as_deref(), Some("file_tidak_terbaca"));
    let sisa: Vec<String> = disk.all_files("impor-data-lama").try_collect().await?;
    assert!(sisa.is_empty());
    Ok(())
}

#[laravel::test]
async fn imp_01_file_selain_xls_atau_xlsx_ditolak(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    let csv = Attachment::from_data(b"no,nama".to_vec(), "data-lama.csv");

    unggah(&app, &admin, csv).await.assert_invalid(&["file"]);
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM impor_batch")
        .scalar()
        .await?;
    assert_eq!(jumlah, Some(0));
    Ok(())
}

#[laravel::test]
async fn imp_01_dpd_tidak_boleh_membuka_atau_mengunggah(app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    storage::fake("local")?;
    let kode_kabkota = KodeWilayah::dari("3507")?;
    let dpd = buat_akun("dpd.malang", JenisAkun::Dpd { kode_kabkota }).await?;

    app.get("/impor").acting_as(&dpd).await.assert_forbidden();
    unggah(&app, &dpd, lembar()).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn imp_01_batch_yang_tidak_ada_404(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.uji").await?;
    let id = laravel::str::uuid7();
    app.get(format!("/impor/{id}"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}
