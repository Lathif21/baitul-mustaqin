//! IZN-01 s.d. IZN-03, NIK-03: penerbitan, pembatalan, kedaluwarsa, dan daftar izin.

use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

/// Santri sintetis ber-NIK valid di Kab. Malang yang didaftarkan Admin, dan akun DPD Kab. Malang.
struct Siap {
    admin: Pengguna,
    dpd: Pengguna,
    santri: String,
}

async fn siapkan(app: &Application) -> laravel::Result<Siap> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    Ok(Siap {
        admin,
        dpd,
        santri: id_santri().await?,
    })
}

async fn terbitkan(app: &Application, oleh: &Pengguna, santri: &str) -> TestResponse {
    let formulir = format!("/santri/{santri}/izin");
    app.post(&formulir).from(&formulir).acting_as(oleh).await
}

async fn jumlah(sql_status: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM izin WHERE status = {sql_status}")
        .scalar()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

async fn id_izin() -> laravel::Result<String> {
    let id: Option<String> =
        db::query!("SELECT id::text FROM izin ORDER BY diterbitkan_at DESC LIMIT 1")
            .scalar()
            .await?;
    id.ok_or_else(|| laravel::Error::msg("izin tidak tersimpan"))
}

async fn jumlah_log(aksi: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM log_aktivitas WHERE aksi = {aksi}")
        .scalar()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

async fn tercatat_atas_dpd_malang_selama_30_hari() -> laravel::Result<bool> {
    let benar: Option<bool> = db::query!(
        "SELECT i.dpd_id = d.id AND i.kedaluwarsa_at = i.diterbitkan_at + interval '30 days'
         FROM izin i, dpd d WHERE d.kode_kabkota = '3507'"
    )
    .scalar()
    .await?;
    Ok(benar == Some(true))
}

/// Membatalkan izin dari halaman daftar izin.
async fn batalkan(app: &Application, oleh: &Pengguna, izin: &str) -> TestResponse {
    app.post(format!("/izin/{izin}/batalkan"))
        .from("/izin")
        .acting_as(oleh)
        .await
}

/// 37 hari setelah [`pagi_ini`]: izin yang terbit pagi itu sudah kedaluwarsa.
fn bulan_depan(app: &Application) -> laravel::Result<()> {
    app.travel_to("2027-01-12T03:00:00Z".parse::<Timestamp>()?);
    Ok(())
}

#[laravel::test]
async fn izn_01_dpd_menerbitkan_izin_atas_dpd_domisili_dan_tercatat(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    terbitkan(&app, &siap.dpd, &siap.santri)
        .await
        .assert_redirect_to(format!("/santri/{}", siap.santri))
        .assert_session_has("status", "Izin terbit dan berlaku 30 hari.");

    assert!(tercatat_atas_dpd_malang_selama_30_hari().await?);
    assert_eq!(jumlah_log("izin_diterbitkan").await?, 1);
    app.get(format!("/santri/{}", siap.santri))
        .acting_as(&siap.dpd)
        .await
        .assert_inertia()
        .has("izin.aktif.kedaluwarsaAt")
        .equals("izin.penolakan.kode", "izin_aktif_sudah_ada");
    Ok(())
}

#[laravel::test]
async fn izn_01_izin_kedua_ditolak_selama_izin_pertama_aktif(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    terbitkan(&app, &siap.dpd, &siap.santri).await;

    terbitkan(&app, &siap.admin, &siap.santri)
        .await
        .assert_session_has("galat", "Santri masih punya izin aktif.");

    assert_eq!(jumlah("aktif").await?, 1);
    Ok(())
}

#[laravel::test]
async fn izn_02_izin_kedaluwarsa_tidak_menghalangi_izin_baru(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    terbitkan(&app, &siap.dpd, &siap.santri).await;
    bulan_depan(&app)?;

    terbitkan(&app, &siap.dpd, &siap.santri)
        .await
        .assert_session_has("status", "Izin terbit dan berlaku 30 hari.");

    app.get("/izin")
        .acting_as(&siap.dpd)
        .await
        .assert_inertia()
        .component("izin/Daftar")
        .has_count("daftar.izin", 2)
        .equals("daftar.izin.0.status", "aktif")
        .equals("daftar.izin.1.status", "kedaluwarsa");
    Ok(())
}

#[laravel::test]
async fn nik_03_santri_tanpa_nik_valid_tidak_bisa_diberi_izin(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    db::query!("UPDATE santri SET nik = NULL, status_nik = 'belum_diisi'")
        .update()
        .await?;

    terbitkan(&app, &siap.dpd, &siap.santri)
        .await
        .assert_session_has("galat", "NIK santri belum valid. Lengkapi NIK lebih dulu.");

    assert_eq!(jumlah("aktif").await?, 0);
    Ok(())
}

#[laravel::test]
async fn izn_01_ditolak_bila_dpd_kabkota_domisili_belum_ada(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(&app, &admin, "3507012001").await;
    let santri = id_santri().await?;

    terbitkan(&app, &admin, &santri).await.assert_session_has(
        "galat",
        "DPD kab/kota domisili santri belum ada. Minta Admin membuat akun DPD-nya.",
    );
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_lain_tidak_bisa_membuka_formulir_atau_menerbitkan(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;

    app.get(format!("/santri/{}/izin", siap.santri))
        .acting_as(&kota)
        .await
        .assert_not_found();
    terbitkan(&app, &kota, &siap.santri)
        .await
        .assert_not_found();
    assert_eq!(jumlah("aktif").await?, 0);
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_lain_tidak_melihat_atau_membatalkan_izin(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    terbitkan(&app, &siap.dpd, &siap.santri).await;
    let kota = buat_dpd("dpd.kota", "3573").await?;

    batalkan(&app, &kota, &id_izin().await?)
        .await
        .assert_not_found();
    app.get("/izin")
        .acting_as(&kota)
        .await
        .assert_inertia()
        .has_count("daftar.izin", 0);
    Ok(())
}

#[laravel::test]
async fn izn_02_dpd_membatalkan_izin_aktif_dan_tercatat(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    terbitkan(&app, &siap.dpd, &siap.santri).await;

    batalkan(&app, &siap.dpd, &id_izin().await?)
        .await
        .assert_redirect_to(format!("/santri/{}", siap.santri))
        .assert_session_has("status", "Izin dibatalkan.");

    assert_eq!(jumlah("dibatalkan").await?, 1);
    assert_eq!(jumlah_log("izin_dibatalkan").await?, 1);
    Ok(())
}

#[laravel::test]
async fn izn_02_izin_yang_sudah_dibatalkan_tidak_bisa_dibatalkan_lagi(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    terbitkan(&app, &siap.dpd, &siap.santri).await;
    let izin = id_izin().await?;
    batalkan(&app, &siap.dpd, &izin).await;
    let pesan = "Izin sudah tidak aktif: sudah dipakai, kedaluwarsa, atau dibatalkan.";

    let kedua = batalkan(&app, &siap.dpd, &izin).await;

    kedua
        .assert_redirect_to("/izin")
        .assert_session_has("galat", pesan);
    assert_eq!(jumlah_log("izin_dibatalkan").await?, 1);
    app.get("/izin?status=dibatalkan")
        .acting_as(&siap.admin)
        .await
        .assert_inertia()
        .has_count("daftar.izin", 1)
        .equals("daftar.status", "dibatalkan");
    Ok(())
}

#[laravel::test]
async fn izn_01_formulir_menampilkan_santri_tanpa_peringatan_jeda(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    app.get(format!("/santri/{}/izin", siap.santri))
        .acting_as(&siap.dpd)
        .await
        .assert_inertia()
        .component("izin/Terbitkan")
        .equals("santri.nomor", "2612063507001")
        .equals("izin.aktif", serde_json::Value::Null)
        .equals("izin.penolakan", serde_json::Value::Null)
        .equals("bolehMasuk", serde_json::Value::Null);
    Ok(())
}
