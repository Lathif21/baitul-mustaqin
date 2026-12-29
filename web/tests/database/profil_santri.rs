use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

/// Admin yang mendaftarkan satu santri sintetis di Tulungrejo, Kab. Malang, tanpa jumlah
/// kedatangan sebelumnya.
async fn santri_terdaftar(app: &Application) -> laravel::Result<(Pengguna, String)> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    Ok((admin, id_santri().await?))
}

async fn isi_kedatangan(app: &Application, oleh: &Pengguna, isian: [&str; 2]) -> TestResponse {
    let [santri, jumlah] = isian;
    let url = format!("/santri/{santri}/kedatangan-sebelumnya");
    app.post(&url)
        .from(&url)
        .acting_as(oleh)
        .form([("jumlah", jumlah)])
        .await
}

/// Santri impor sintetis tanpa nomor santri di Kota Malang, dengan jumlah kedatangan itu.
async fn santri_impor(nama: &str, sebelumnya: Option<i32>) -> laravel::Result<()> {
    db::query!(
        "WITH s AS (
            INSERT INTO santri (id, nama, jenis_kelamin, status_nik, jumlah_kedatangan_sebelumnya,
                                perlu_cek_kedatangan, created_at, updated_at)
            VALUES (gen_random_uuid(), {nama}, 'L', 'belum_diisi', {sebelumnya}, true, now(), now())
            RETURNING id)
         INSERT INTO domisili (id, santri_id, kode_desa, kode_kabkota, berlaku_sejak, created_at,
                               updated_at)
         SELECT gen_random_uuid(), id, '3573011001', '3573', DATE '2020-01-01', now(), now()
         FROM s"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test]
async fn san_05_profil_menampilkan_data_diri_dan_status_kedatangan(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    app.get(format!("/santri/{santri}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("santri/Profil")
        .equals("santri.dataDiri.nik", "3507011203990001")
        .equals("santri.dataDiri.noHp", "081234567890")
        .equals("santri.kedatangan.status", "Belum pernah datang")
        .equals("santri.kedatangan.perluCek", false)
        .equals("bolehUbahKedatangan", true)
        .has_count("santri.riwayatDomisili", 1);
    Ok(())
}

#[laravel::test]
async fn san_06_status_dihitung_ulang_setelah_admin_mengisi(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    isi_kedatangan(&app, &admin, [&santri, "9"])
        .await
        .assert_redirect_to(format!("/santri/{santri}"));
    let profil = app.get(format!("/santri/{santri}")).acting_as(&admin);
    profil
        .await
        .assert_inertia()
        .equals("santri.kedatangan.sebelumnya", 9)
        .equals("santri.kedatangan.status", "Ke-9");

    isi_kedatangan(&app, &admin, [&santri, "11"]).await;
    let profil = app.get(format!("/santri/{santri}")).acting_as(&admin);
    profil
        .await
        .assert_inertia()
        .equals("santri.kedatangan.status", "Sering");
    Ok(())
}

#[laravel::test]
async fn san_06_isian_kosong_kembali_belum_diisi_dan_tanda_cek_hilang(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;
    db::query!("UPDATE santri SET jumlah_kedatangan_sebelumnya = 40, perlu_cek_kedatangan = true")
        .update()
        .await?;

    isi_kedatangan(&app, &admin, [&santri, ""]).await;

    let baris = db::query!(
        "SELECT jumlah_kedatangan_sebelumnya IS NULL AND NOT perlu_cek_kedatangan FROM santri"
    );
    assert_eq!(baris.scalar::<bool>().await?, Some(true));
    Ok(())
}

#[laravel::test]
async fn san_06_jumlah_negatif_atau_bukan_angka_ditolak(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    for salah in ["-1", "dua", "1.5"] {
        isi_kedatangan(&app, &admin, [&santri, salah])
            .await
            .assert_redirect_back_with_errors(&["jumlah"]);
    }
    Ok(())
}

#[laravel::test]
async fn auth_04_dpd_tidak_bisa_mengisi_kedatangan_sebelumnya(
    app: Application,
) -> laravel::Result<()> {
    let (_, santri) = santri_terdaftar(&app).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    let url = format!("/santri/{santri}/kedatangan-sebelumnya");

    app.get(&url).acting_as(&dpd).await.assert_forbidden();
    isi_kedatangan(&app, &dpd, [&santri, "3"])
        .await
        .assert_forbidden();
    app.get(format!("/santri/{santri}"))
        .acting_as(&dpd)
        .await
        .assert_inertia()
        .equals("bolehUbahKedatangan", false);
    Ok(())
}

#[laravel::test]
async fn log_01_pengisian_kedatangan_sebelumnya_dicatat(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    isi_kedatangan(&app, &admin, [&santri, "2"]).await;

    let entitas: Option<String> = db::query!(
        "SELECT entitas_id::text FROM log_aktivitas
         WHERE aksi = 'kedatangan_sebelumnya_diubah' AND entitas = 'santri' AND alasan IS NULL"
    )
    .scalar()
    .await?;
    assert_eq!(entitas, Some(santri));
    Ok(())
}

#[laravel::test]
async fn san_06_daftar_disaring_belum_diisi_dan_dibatasi_wilayah(
    app: Application,
) -> laravel::Result<()> {
    let (admin, _) = santri_terdaftar(&app).await?;
    santri_impor("Santri Impor Belum", None).await?;
    santri_impor("Santri Impor Sudah", Some(4)).await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;

    let semua = app.get("/santri").acting_as(&admin).await;
    semua
        .assert_inertia()
        .component("santri/Daftar")
        .has_count("daftar.santri", 3);
    let belum = app.get("/santri?belum_diisi=true").acting_as(&admin).await;
    belum
        .assert_inertia()
        .has_count("daftar.santri", 2)
        .equals("daftar.santri.0.nomor", "2612063507001")
        .equals("daftar.saringan", "belum_diisi");
    let dpd = app.get("/santri").acting_as(&malang).await;
    dpd.assert_inertia().has_count("daftar.santri", 1);
    Ok(())
}

#[laravel::test]
async fn san_06_daftar_dibagi_per_halaman(app: Application) -> laravel::Result<()> {
    let (admin, _) = santri_terdaftar(&app).await?;
    for urutan in 0..50 {
        santri_impor(&format!("Santri Impor {urutan}"), None).await?;
    }

    let pertama = app.get("/santri").acting_as(&admin).await;
    pertama
        .assert_inertia()
        .has_count("daftar.santri", 50)
        .equals("daftar.adaBerikutnya", true);
    let kedua = app.get("/santri?halaman=2").acting_as(&admin).await;
    kedua
        .assert_inertia()
        .has_count("daftar.santri", 1)
        .equals("daftar.halaman", 2)
        .equals("daftar.adaBerikutnya", false);
    Ok(())
}

#[laravel::test]
async fn nik_02_formulir_menaut_ke_pemilik_nik_hanya_bila_berhak(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;

    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_back_with_errors(&["nik"])
        .assert_session_has("pemilik_nik", santri.as_str());
    daftarkan(&app, &kota, "3573011001")
        .await
        .assert_redirect_back_with_errors(&["nik"])
        .assert_session_missing("pemilik_nik");
    Ok(())
}
