//! NIK-03, OP-04, D-74: Admin atau DPD wilayahnya melengkapi NIK santri tanpa NIK, dengan
//! persetujuan bila belum ada; bagian tanggal lahir yang tidak diketahui tidak dicek.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::pendaftaran_santri::{NIK, buat_dpd, siapkan_wilayah};

/// Santri data lama sintetis di Kab. Malang: tanpa NIK, persetujuan, dan tanggal lahir.
async fn santri_lama(jenis_kelamin: &str) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    db::query!(
        "INSERT INTO santri (id, nama, jenis_kelamin, created_at, updated_at)
         VALUES ({id}::uuid, 'Santri Lama Sintetis', {jenis_kelamin}, now(), now())"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO domisili (id, santri_id, kode_kabkota, berlaku_sejak, created_at, updated_at)
         VALUES (gen_random_uuid(), {id}::uuid, '3507', DATE '2020-01-01', now(), now())"
    )
    .insert()
    .await?;
    Ok(id)
}

/// DPD Kab. Malang dan satu santri lama laki-laki di wilayahnya.
async fn siap() -> laravel::Result<(Pengguna, String)> {
    siapkan_wilayah().await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    Ok((dpd, santri_lama("L").await?))
}

async fn lengkapi(app: &Application, oleh: &Pengguna, isian: [&str; 3]) -> TestResponse {
    let [santri, nik, persetujuan] = isian;
    let url = format!("/santri/{santri}/nik");
    app.post(&url)
        .from(&url)
        .acting_as(oleh)
        .form([("nik", nik), ("persetujuan", persetujuan)])
        .await
}

async fn nik_tersimpan(santri: &str) -> laravel::Result<Option<String>> {
    let nik: Option<Option<String>> =
        db::query!("SELECT nik::text FROM santri WHERE id = {santri}::uuid")
            .scalar()
            .await?;
    Ok(nik.flatten())
}

async fn valid_dengan_persetujuan(santri: &str) -> laravel::Result<Option<bool>> {
    db::query!(
        "SELECT status_nik = 'valid_lokal' AND persetujuan_oleh IS NOT NULL
         FROM santri WHERE id = {santri}::uuid"
    )
    .scalar()
    .await
}

#[laravel::test]
async fn nik_03_dpd_melengkapi_nik_dan_persetujuan(app: Application) -> laravel::Result<()> {
    let (dpd, santri) = siap().await?;

    lengkapi(&app, &dpd, [&santri, NIK, "1"])
        .await
        .assert_redirect_to(format!("/santri/{santri}"))
        .assert_session_has("status", "NIK tersimpan.");

    assert_eq!(nik_tersimpan(&santri).await?.as_deref(), Some(NIK));
    assert_eq!(valid_dengan_persetujuan(&santri).await?, Some(true));
    let log: Option<i64> =
        db::query!("SELECT count(*) FROM log_aktivitas WHERE aksi = 'nik_dilengkapi'")
            .scalar()
            .await?;
    assert_eq!(log, Some(1));
    Ok(())
}

#[laravel::test]
async fn nik_03_santri_di_luar_wilayah_404(app: Application) -> laravel::Result<()> {
    let (_, santri) = siap().await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;

    let url = format!("/santri/{santri}/nik");
    app.get(&url).acting_as(&kota).await.assert_not_found();
    lengkapi(&app, &kota, [&santri, NIK, "1"])
        .await
        .assert_not_found();
    assert_eq!(nik_tersimpan(&santri).await?, None);
    Ok(())
}

#[laravel::test]
async fn nik_03_jenis_kelamin_yang_tidak_cocok_ditolak(app: Application) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    let putri = santri_lama("P").await?;

    lengkapi(&app, &dpd, [&putri, NIK, "1"])
        .await
        .assert_invalid(&["nik"]);

    assert_eq!(nik_tersimpan(&putri).await?, None);
    Ok(())
}

#[laravel::test]
async fn nik_03_persetujuan_wajib_bila_belum_ada(app: Application) -> laravel::Result<()> {
    let (dpd, santri) = siap().await?;

    lengkapi(&app, &dpd, [&santri, NIK, "0"])
        .await
        .assert_invalid(&["persetujuan"]);

    assert_eq!(nik_tersimpan(&santri).await?, None);
    Ok(())
}

#[laravel::test]
async fn nik_02_nik_milik_santri_di_wilayah_menaut_ke_pemiliknya(
    app: Application,
) -> laravel::Result<()> {
    let (dpd, santri) = siap().await?;
    let pemilik = santri_lama("L").await?;
    db::query!(
        "UPDATE santri SET nik = {NIK}, status_nik = 'valid_lokal' WHERE id = {pemilik}::uuid"
    )
    .update()
    .await?;

    lengkapi(&app, &dpd, [&santri, NIK, "1"])
        .await
        .assert_redirect_to(format!("/santri/{santri}/nik"))
        .assert_session_has("pemilik_nik", pemilik.as_str());

    assert_eq!(nik_tersimpan(&santri).await?, None);
    Ok(())
}

#[laravel::test]
async fn nik_03_santri_yang_sudah_ber_nik_kembali_ke_profil(
    app: Application,
) -> laravel::Result<()> {
    let (dpd, santri) = siap().await?;
    lengkapi(&app, &dpd, [&santri, NIK, "1"]).await;

    app.get(format!("/santri/{santri}/nik"))
        .acting_as(&dpd)
        .await
        .assert_redirect_to(format!("/santri/{santri}"));
    Ok(())
}

#[laravel::test]
async fn san_07_nik_baru_dicocokkan_dengan_identitas_lama(app: Application) -> laravel::Result<()> {
    let (dpd, santri) = siap().await?;
    let lama = santri_lama("L").await?;
    db::query!("UPDATE santri SET nomor_identitas_lama = {NIK} WHERE id = {lama}::uuid")
        .update()
        .await?;

    lengkapi(&app, &dpd, [&santri, NIK, "1"]).await;

    let alasan: Option<String> = db::query!("SELECT alasan FROM calon_duplikat")
        .scalar()
        .await?;
    assert_eq!(alasan.as_deref(), Some("nik"));
    Ok(())
}
