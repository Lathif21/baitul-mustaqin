//! KRT-01, KRT-02, OP-05, OP-06, D-23: Admin membuka kartu santri dari profil dan mencetaknya;
//! cetak dicatat di log dengan ID santri saja.

use laravel::db;
use laravel::inertia::AssertablePage;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

/// Admin dan satu santri sintetis berfoto di Tulungrejo, Kab. Malang.
async fn santri_berfoto(app: &Application) -> laravel::Result<(Pengguna, String)> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.kartu").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    Ok((admin, id_santri().await?))
}

async fn kartu(app: &Application, oleh: &Pengguna, santri: &str) -> AssertablePage {
    let halaman = app
        .get(format!("/santri/{santri}/kartu"))
        .acting_as(oleh)
        .await
        .assert_inertia();
    halaman.component("santri/Kartu");
    halaman
}

async fn cetak(app: &Application, oleh: &Pengguna, santri: &str) -> TestResponse {
    let url = format!("/santri/{santri}/kartu");
    app.post(format!("{url}/cetak"))
        .from(&url)
        .acting_as(oleh)
        .await
}

async fn ubah_santri(santri: &str, kolom_kosong: &str) -> laravel::Result<()> {
    let (foto, nomor) = (kolom_kosong == "foto", kolom_kosong == "nomor");
    db::query!(
        "UPDATE santri SET foto_path = CASE WHEN {foto} THEN NULL ELSE foto_path END,
                           nomor_santri = CASE WHEN {nomor} THEN NULL ELSE nomor_santri END
         WHERE id = {santri}::uuid"
    )
    .update()
    .await?;
    Ok(())
}

async fn nomor_santri(santri: &str) -> laravel::Result<Option<String>> {
    db::query!("SELECT nomor_santri FROM santri WHERE id = {santri}::uuid")
        .scalar()
        .await
}

async fn log_kartu() -> laravel::Result<Vec<(String, Option<String>, Option<String>)>> {
    let baris = db::query!(
        "SELECT entitas, entitas_id, alasan FROM log_aktivitas WHERE aksi = 'kartu_dicetak'"
    )
    .select()
    .await?;
    let baca = |satu: &db::AnyRow| -> laravel::Result<_> {
        Ok((
            satu.try_get("entitas")?,
            satu.try_get("entitas_id")?,
            satu.try_get("alasan")?,
        ))
    };
    baris.iter().map(baca).collect()
}

#[laravel::test]
async fn krt_01_kartu_berisi_data_santri_dan_boleh_dicetak(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;
    let nomor = nomor_santri(&santri).await?.unwrap_or_default();

    kartu(&app, &admin, &santri)
        .await
        .equals("kartu.santriId", santri.as_str())
        .equals("kartu.nomor", nomor.as_str())
        .equals("kartu.nama", "Ahmad Sintetis")
        .equals("kartu.jenisKelamin", "L")
        .equals("kartu.tempatLahir", "Malang")
        .equals("kartu.tanggalLahir", "1999-03-12")
        .equals("kartu.pekerjaan", Value::Null)
        .equals("kartu.adaFoto", true)
        .has_count("alasan", 0);
    Ok(())
}

#[laravel::test]
async fn krt_01_alamat_kartu_dipecah_per_wilayah(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;

    kartu(&app, &admin, &santri)
        .await
        .has_count("kartu.alamat", 5)
        .equals("kartu.alamat.1", "Desa/Kel. Tulungrejo")
        .equals("kartu.alamat.2", "Kec. Donomulyo")
        .equals("kartu.alamat.3", "Kabupaten Malang")
        .equals("kartu.alamat.4", "Jawa Timur");
    Ok(())
}

#[laravel::test]
async fn krt_01_qr_kartu_berupa_svg(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;

    kartu(&app, &admin, &santri).await.scope("kartu", |kartu| {
        let qr = kartu.prop("qr").and_then(Value::as_str).unwrap_or_default();
        assert!(qr.starts_with("data:image/svg+xml,"), "qr: {qr:.40}");
        kartu.etc()
    });
    Ok(())
}

#[laravel::test]
async fn op_05_tanpa_foto_kartu_tidak_bisa_dicetak(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;
    ubah_santri(&santri, "foto").await?;

    kartu(&app, &admin, &santri)
        .await
        .equals("kartu.adaFoto", false)
        .has_count("alasan", 1)
        .equals("alasan.0", "Foto santri belum ada.");
    cetak(&app, &admin, &santri)
        .await
        .assert_invalid(&["kartu"]);

    assert!(log_kartu().await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn krt_01_tanpa_nomor_santri_kartu_tidak_bisa_dicetak(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;
    ubah_santri(&santri, "nomor").await?;

    kartu(&app, &admin, &santri)
        .await
        .equals("kartu.qr", Value::Null)
        .has_count("alasan", 1)
        .equals("alasan.0", "Nomor santri belum ada.");
    cetak(&app, &admin, &santri)
        .await
        .assert_invalid(&["kartu"]);
    Ok(())
}

#[laravel::test]
async fn log_01_cetak_kartu_dicatat_dengan_id_santri_saja(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;

    cetak(&app, &admin, &santri)
        .await
        .assert_redirect_to(format!("/santri/{santri}/kartu"));

    let entri = (String::from("santri"), Some(santri), None);
    assert_eq!(log_kartu().await?, [entri]);
    Ok(())
}

#[laravel::test]
async fn op_06_dpd_tidak_bisa_membuka_atau_mencetak_kartu(app: Application) -> laravel::Result<()> {
    let (_, santri) = santri_berfoto(&app).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    app.get(format!("/santri/{santri}/kartu"))
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    cetak(&app, &dpd, &santri).await.assert_forbidden();

    assert!(log_kartu().await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn op_06_profil_menampilkan_tautan_kartu_hanya_untuk_admin(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_berfoto(&app).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;

    for (oleh, boleh) in [(&admin, true), (&dpd, false)] {
        app.get(format!("/santri/{santri}"))
            .acting_as(oleh)
            .await
            .assert_inertia()
            .equals("bolehCetakKartu", boleh);
    }
    Ok(())
}

#[laravel::test]
async fn krt_01_kartu_santri_yang_tidak_ada_tidak_ditemukan(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.kartu").await?;
    let santri = laravel::str::uuid7().to_string();

    app.get(format!("/santri/{santri}/kartu"))
        .acting_as(&admin)
        .await
        .assert_not_found();
    cetak(&app, &admin, &santri).await.assert_not_found();
    Ok(())
}
