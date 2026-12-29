//! TTP-05, D-77: Admin melihat dan menambah loker; mengelola jenis barang titipan.

use laravel::db;
use laravel::testing::prelude::*;

use crate::bantuan::{buat_admin, siapkan_kabkota};
use crate::pendaftaran_santri::buat_dpd;

async fn jumlah_log(aksi: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM log_aktivitas WHERE aksi = {aksi}")
        .scalar()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

async fn id_jenis(nama: &str) -> laravel::Result<String> {
    let id: Option<String> = db::query!("SELECT id::text FROM jenis_barang WHERE nama = {nama}")
        .scalar()
        .await?;
    id.ok_or_else(|| laravel::Error::msg("jenis barang tidak tersimpan"))
}

#[laravel::test]
async fn ttp_05_ada_seratus_loker_putra_dan_seratus_loker_putri(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;

    app.get("/loker")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("loker/Daftar")
        .has_count("loker", 200)
        .equals("loker.0.kode", "PA-001")
        .equals("loker.0.penitipanAktif", 0)
        .equals("loker.100.kode", "PI-001")
        .equals("loker.199.kode", "PI-100");
    Ok(())
}

#[laravel::test]
async fn ttp_05_admin_menambah_loker_dengan_nomor_berikutnya(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;

    app.post("/loker")
        .acting_as(&admin)
        .form([("jenis_kelamin", "P")])
        .await
        .assert_session_has("status", "Loker PI-101 ditambahkan.");

    let jenis: Option<String> = db::query!("SELECT jenis_kelamin FROM loker WHERE kode = 'PI-101'")
        .scalar()
        .await?;
    assert_eq!(jenis.as_deref(), Some("P"));
    assert_eq!(jumlah_log("loker_ditambah").await?, 1);
    Ok(())
}

#[laravel::test]
async fn ttp_05_database_menolak_kode_loker_yang_tidak_sesuai_jenis(
    _app: Application,
) -> laravel::Result<()> {
    let id = laravel::str::uuid7().to_string();

    let hasil = db::query!(
        "INSERT INTO loker (id, kode, jenis_kelamin, created_at, updated_at)
         VALUES ({id}::uuid, 'PA-500', 'P', now(), now())"
    )
    .insert()
    .await;

    assert!(hasil.is_err());
    Ok(())
}

#[laravel::test]
async fn ttp_01_admin_menambah_jenis_barang_dan_menolak_nama_sama(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let tambah = async |nama: &str| {
        let isian = [("nama", nama)];
        app.post("/jenis-barang")
            .acting_as(&admin)
            .form(isian)
            .await
    };

    tambah(" Ponsel ").await.assert_redirect_to("/jenis-barang");
    tambah("PONSEL").await.assert_invalid(&["nama"]);

    id_jenis("Ponsel").await?;
    assert_eq!(jumlah_log("jenis_barang_dibuat").await?, 1);
    Ok(())
}

#[laravel::test]
async fn ttp_01_admin_mengganti_nama_jenis_barang(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    app.post("/jenis-barang")
        .acting_as(&admin)
        .form([("nama", "Ponsel")])
        .await;
    let id = id_jenis("Ponsel").await?;

    app.put(format!("/jenis-barang/{id}"))
        .acting_as(&admin)
        .form([("nama", "Telepon genggam")])
        .await
        .assert_redirect_to("/jenis-barang");

    assert_eq!(id_jenis("Telepon genggam").await?, id);
    assert_eq!(jumlah_log("jenis_barang_diubah").await?, 1);
    Ok(())
}

#[laravel::test]
async fn ttp_01_jenis_barang_yang_tidak_ada_tidak_ditemukan(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;

    app.get(format!("/jenis-barang/{}/ubah", laravel::str::uuid7()))
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn ttp_05_dpd_tidak_bisa_mengelola_loker_dan_jenis_barang(
    app: Application,
) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    app.get("/loker").acting_as(&dpd).await.assert_forbidden();
    let isian = [("jenis_kelamin", "L")];
    app.post("/loker")
        .acting_as(&dpd)
        .form(isian)
        .await
        .assert_forbidden();
    app.get("/jenis-barang")
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    Ok(())
}
