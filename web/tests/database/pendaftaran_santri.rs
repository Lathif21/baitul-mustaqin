use laravel::db;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::features::akun::infrastructure::Pengguna;
use app::features::akun::use_cases::JenisAkun;
use app::features::nik::domain::{Nik, RepositoriPemilikNik};
use app::features::nik::infrastructure::RepositoriPemilikNikDatabase;
use app::features::wilayah::domain::KodeWilayah;

use crate::bantuan::{buat_admin, buat_akun, siapkan_kabkota};

/// NIK sintetis laki-laki lahir 12-03-1999 di kecamatan Donomulyo (350701).
pub const NIK: &str = "3507011203990001";

/// Kab. Malang sampai desa, ditambah Kota Malang sampai desa untuk cek cakupan DPD.
pub async fn siapkan_wilayah() -> laravel::Result<()> {
    siapkan_kabkota().await?;
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at) VALUES
         ('350701', 'Donomulyo', 'kecamatan', '3507', now(), now()),
         ('3507012001', 'Tulungrejo', 'desa', '350701', now(), now()),
         ('3573', 'Kota Malang', 'kabkota', '35', now(), now()),
         ('357301', 'Klojen', 'kecamatan', '3573', now(), now()),
         ('3573011001', 'Kauman', 'desa', '357301', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

/// 6 Desember 2026 pukul 10.00 WIB.
pub fn pagi_ini(app: &Application) -> laravel::Result<()> {
    app.travel_to("2026-12-06T03:00:00Z".parse::<Timestamp>()?);
    Ok(())
}

fn isian(kode_desa: &str, persetujuan: &str) -> Vec<(&'static str, String)> {
    let isian = [
        ("nama", "Ahmad Sintetis"),
        ("jenis_kelamin", "L"),
        ("tempat_lahir", "Malang"),
        ("tanggal_lahir", "1999-03-12"),
        ("nik", NIK),
        ("no_hp", "0812-3456-7890"),
        ("rt", "1"),
        ("rw", "2"),
    ];
    let mut isian: Vec<_> = isian.map(|(k, v)| (k, v.to_owned())).to_vec();
    isian.push(("kode_desa", kode_desa.to_owned()));
    isian.push(("persetujuan", persetujuan.to_owned()));
    isian
}

fn foto(lebar: u32, tinggi: u32) -> Attachment {
    Attachment::fake_image("foto.png", lebar, tinggi)
}

pub async fn daftarkan(app: &Application, oleh: &Pengguna, kode_desa: &str) -> TestResponse {
    app.post("/santri")
        .from("/santri/baru")
        .acting_as(oleh)
        .attach("foto", foto(300, 400))
        .form(isian(kode_desa, "1"))
        .await
}

async fn jumlah_santri() -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM santri").scalar().await?;
    Ok(jumlah.unwrap_or_default())
}

pub async fn id_santri() -> laravel::Result<String> {
    let id: Option<String> = db::query!("SELECT id::text FROM santri").scalar().await?;
    id.ok_or_else(|| laravel::Error::msg("santri tidak tersimpan"))
}

#[laravel::test]
async fn san_01_admin_mendaftarkan_santri_dengan_nomor_dan_tetap_di_formulir(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    pagi_ini(&app)?;
    let disk = storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru")
        .assert_session_has("status", "Santri tersimpan dengan nomor 2612063507001.");

    let foto: Option<String> = db::query!("SELECT foto_path FROM santri").scalar().await?;
    let foto = foto.ok_or_else(|| laravel::Error::msg("foto tidak tersimpan"))?;
    assert!(foto.starts_with("foto-santri/") && !foto.contains(NIK));
    disk.assert_exists(&foto).await;
    Ok(())
}

#[laravel::test]
async fn priv_02_persetujuan_dicatat_dengan_waktu_dan_pencatat(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");

    let oleh: Option<String> = db::query!(
        "SELECT persetujuan_oleh::text FROM santri
         WHERE persetujuan_at = '2026-12-06T03:00:00Z'::timestamptz"
    )
    .scalar()
    .await?;
    assert_eq!(oleh, Some(admin.id.to_string()));
    Ok(())
}

#[laravel::test]
async fn priv_02_santri_tanpa_persetujuan_tidak_tersimpan(app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    app.post("/santri")
        .from("/santri/baru")
        .acting_as(&admin)
        .attach("foto", foto(300, 400))
        .form(isian("3507012001", "0"))
        .await
        .assert_redirect_back_with_errors(&["persetujuan"]);

    assert_eq!(jumlah_santri().await?, 0);
    Ok(())
}

#[laravel::test]
async fn foto_02_foto_yang_bukan_3_4_ditolak(app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    let disk = storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    app.post("/santri")
        .from("/santri/baru")
        .acting_as(&admin)
        .attach("foto", foto(400, 400))
        .form(isian("3507012001", "1"))
        .await
        .assert_redirect_back_with_errors(&["foto"]);

    let file: Vec<String> = disk.files("foto-santri").try_collect().await?;
    assert!(file.is_empty());
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_tidak_bisa_mendaftarkan_domisili_di_luar_kabkotanya(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    storage::fake("local")?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    daftarkan(&app, &dpd, "3573011001")
        .await
        .assert_redirect_back_with_errors(&["kode_desa"]);

    assert_eq!(jumlah_santri().await?, 0);
    Ok(())
}

#[laravel::test]
async fn nik_02_nik_yang_sudah_dipakai_ditolak_dan_pemiliknya_ditemukan(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");

    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_back_with_errors(&["nik"]);

    let pemilik = RepositoriPemilikNikDatabase.cari(&Nik::dari(NIK)?).await?;
    let pemilik = pemilik.ok_or_else(|| laravel::Error::msg("pemilik NIK tidak ditemukan"))?;
    assert_eq!(pemilik.santri_id, id_santri().await?);
    assert_eq!(pemilik.kode_kabkota.nilai(), "3507");
    Ok(())
}

#[laravel::test]
async fn nik_02_database_menolak_nik_ganda(app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");

    let ganda = db::transaction(async |_| {
        db::query!(
            "INSERT INTO santri (id, nama, jenis_kelamin, nik, status_nik, created_at, updated_at)
             VALUES (gen_random_uuid(), 'Santri Ganda', 'L', {NIK}, 'valid_lokal', now(), now())"
        )
        .insert()
        .await
    })
    .await;

    assert!(ganda.is_err_and(|galat| db::is_unique_violation(&galat)));
    Ok(())
}

#[laravel::test]
async fn priv_04_foto_hanya_untuk_pengguna_yang_berhak(app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;
    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    let url = format!("/santri/{}/foto", id_santri().await?);

    app.get(&url).acting_as(&admin).await.assert_ok();
    app.get(&url).acting_as(&malang).await.assert_ok();
    app.get(&url).acting_as(&kota).await.assert_not_found();
    app.get(&url).await.assert_redirect_to("/masuk");
    Ok(())
}

pub async fn buat_dpd(username: &str, kabkota: &str) -> laravel::Result<Pengguna> {
    let kode_kabkota = KodeWilayah::dari(kabkota)?;
    buat_akun(username, JenisAkun::Dpd { kode_kabkota }).await
}

#[laravel::test]
async fn san_01_formulir_dpd_hanya_memuat_kabkota_dpd_itu(app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    app.get("/santri/baru?kabkota=3573")
        .acting_as(&dpd)
        .await
        .assert_inertia()
        .component("santri/Baru")
        .equals("wilayahTetap", true)
        .equals("wilayah.terpilih.kabkota", "3507")
        .has_count("wilayah.kabkota", 1)
        .has_count("wilayah.kecamatan", 1);
    Ok(())
}

#[laravel::test]
async fn log_01_pendaftaran_santri_dicatat_tanpa_data_pribadi(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;

    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");

    let entitas: Option<String> = db::query!(
        "SELECT entitas_id::text FROM log_aktivitas
         WHERE aksi = 'santri_dibuat' AND entitas = 'santri' AND alasan IS NULL"
    )
    .scalar()
    .await?;
    assert_eq!(entitas, Some(id_santri().await?));
    Ok(())
}
