use laravel::testing::prelude::*;

use app::features::akun::use_cases::JenisAkun;
use app::features::wilayah::domain::KodeWilayah;

use crate::bantuan::{buat_admin, buat_akun, siapkan_kabkota};

#[laravel::test]
async fn ui_02_setiap_halaman_menerima_nama_dan_role_pengguna_saja(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Beranda")
        .scope("pengguna", |pengguna| {
            pengguna
                .equals("namaTampilan", "Uji admin")
                .equals("isAdmin", true)
        });
    Ok(())
}

#[laravel::test]
async fn ui_02_akun_dpd_ditandai_bukan_admin(app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    let kode_kabkota = KodeWilayah::dari("3507")?;
    let dpd = buat_akun("dpd-malang", JenisAkun::Dpd { kode_kabkota }).await?;

    app.get("/")
        .acting_as(&dpd)
        .await
        .assert_inertia()
        .equals("pengguna.isAdmin", false);
    Ok(())
}

#[laravel::test]
async fn ui_02_tamu_tidak_menerima_data_pengguna(app: Application) -> laravel::Result<()> {
    app.get("/masuk")
        .await
        .assert_inertia()
        .component("akun/Masuk")
        .equals("pengguna", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn ui_02_halaman_tidak_ada_memakai_halaman_kesalahan(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    app.get("/tidak-ada")
        .acting_as(&admin)
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
    Ok(())
}
