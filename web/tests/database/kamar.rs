//! KMR-01, D-77: Admin mengelola master kamar; kamar tidak dihapus, hanya dinonaktifkan.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::{buat_admin, siapkan_kabkota};
use crate::pendaftaran_santri::buat_dpd;

async fn tambah_kamar(
    app: &Application,
    admin: &Pengguna,
    isian: [(&str, &str); 2],
) -> TestResponse {
    app.post("/kamar").acting_as(admin).form(isian).await
}

async fn id_kamar(nomor: &str) -> laravel::Result<String> {
    let id: Option<String> = db::query!("SELECT id::text FROM kamar WHERE nomor = {nomor}")
        .scalar()
        .await?;
    id.ok_or_else(|| laravel::Error::msg("kamar tidak tersimpan"))
}

async fn jumlah(aksi: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> =
        db::query!("SELECT count(*) FROM log_aktivitas WHERE aksi = {aksi} AND entitas = 'kamar'")
            .scalar()
            .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn kmr_01_admin_menambah_kamar_dan_tercatat_di_log(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;

    tambah_kamar(&app, &admin, [("nomor", " A1 "), ("jenis_kelamin", "L")])
        .await
        .assert_redirect_to("/kamar");

    id_kamar("A1").await?;
    assert_eq!(jumlah("kamar_dibuat").await?, 1);
    Ok(())
}

#[laravel::test]
async fn kmr_01_nomor_kamar_yang_sama_ditolak(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    tambah_kamar(&app, &admin, [("nomor", "A1"), ("jenis_kelamin", "L")]).await;

    tambah_kamar(&app, &admin, [("nomor", "a1"), ("jenis_kelamin", "P")])
        .await
        .assert_invalid(&["nomor"]);

    assert_eq!(jumlah("kamar_dibuat").await?, 1);
    Ok(())
}

#[laravel::test]
async fn kmr_01_database_menolak_nomor_sama_dengan_spasi(_app: Application) -> laravel::Result<()> {
    let sisip = async |nomor: &str| {
        let id = laravel::str::uuid7().to_string();
        db::query!(
            "INSERT INTO kamar (id, nomor, jenis_kelamin, created_at, updated_at)
             VALUES ({id}::uuid, {nomor}, 'L', now(), now())"
        )
        .insert()
        .await
    };
    sisip("B1").await?;

    let galat = sisip(" b1 ").await.err();

    assert!(galat.is_some_and(|galat| db::is_unique_violation(&galat)));
    Ok(())
}

#[laravel::test]
async fn kmr_01_mengubah_nomor_dan_jenis_kelamin(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    tambah_kamar(&app, &admin, [("nomor", "A1"), ("jenis_kelamin", "L")]).await;
    let id = id_kamar("A1").await?;

    app.put(format!("/kamar/{id}"))
        .acting_as(&admin)
        .form([("nomor", "B2"), ("jenis_kelamin", "P")])
        .await
        .assert_redirect_to("/kamar");

    assert_eq!(id_kamar("B2").await?, id);
    assert_eq!(jumlah("kamar_diubah").await?, 1);
    Ok(())
}

#[laravel::test]
async fn kmr_01_kamar_nonaktif_tetap_tampil_di_daftar(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    tambah_kamar(&app, &admin, [("nomor", "A1"), ("jenis_kelamin", "L")]).await;
    let id = id_kamar("A1").await?;

    app.post(format!("/kamar/{id}/nonaktifkan"))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.get("/kamar")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("kamar/Daftar")
        .has_count("kamar", 1)
        .equals("kamar.0.aktif", false);
    assert_eq!(jumlah("kamar_dinonaktifkan").await?, 1);
    Ok(())
}

#[laravel::test]
async fn kmr_01_kamar_nonaktif_bisa_diaktifkan_lagi(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    tambah_kamar(&app, &admin, [("nomor", "A1"), ("jenis_kelamin", "L")]).await;
    let id = id_kamar("A1").await?;
    app.post(format!("/kamar/{id}/nonaktifkan"))
        .acting_as(&admin)
        .await;

    app.post(format!("/kamar/{id}/aktifkan"))
        .acting_as(&admin)
        .await;

    let aktif: Option<bool> = db::query!("SELECT aktif FROM kamar WHERE id = {id}::uuid")
        .scalar()
        .await?;
    assert_eq!(aktif, Some(true));
    assert_eq!(jumlah("kamar_diaktifkan").await?, 1);
    Ok(())
}

#[laravel::test]
async fn kmr_01_kamar_yang_tidak_ada_tidak_ditemukan(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin.pusat").await?;
    let id = laravel::str::uuid7();

    app.get(format!("/kamar/{id}/ubah"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.post(format!("/kamar/{id}/nonaktifkan"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn kmr_01_dpd_tidak_bisa_mengelola_kamar(app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    app.get("/kamar").acting_as(&dpd).await.assert_forbidden();
    tambah_kamar(&app, &dpd, [("nomor", "A1"), ("jenis_kelamin", "L")])
        .await
        .assert_forbidden();
    Ok(())
}
