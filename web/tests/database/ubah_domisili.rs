use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{buat_dpd, daftarkan, id_santri, pagi_ini, siapkan_wilayah};

const KAUMAN: &str = "3573011001";
const TULUNGREJO: &str = "3507012001";

/// Admin yang mendaftarkan satu santri di Tulungrejo pada 6 Desember 2026; jam lalu maju ke
/// 20 Desember 2026, agar tanggal pindah bisa setelah domisili pertama berlaku.
async fn santri_terdaftar(app: &Application) -> laravel::Result<(Pengguna, String)> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    daftarkan(app, &admin, TULUNGREJO)
        .await
        .assert_redirect_to("/santri/baru");
    app.travel_to("2026-12-20T03:00:00Z".parse::<Timestamp>()?);
    Ok((admin, id_santri().await?))
}

/// `isian`: ID santri, tanggal pindah (`YYYY-MM-DD`), kode desa, dan RT.
async fn pindah(app: &Application, oleh: &Pengguna, isian: [&str; 4]) -> TestResponse {
    let [santri, tanggal, desa, rt] = isian;
    let url = format!("/santri/{santri}/domisili/pindah");
    app.post(&url)
        .from(&url)
        .acting_as(oleh)
        .form([("tanggal_pindah", tanggal), ("kode_desa", desa), ("rt", rt)])
        .await
}

/// `isian`: ID santri, kode desa, dan RT.
async fn koreksi(app: &Application, oleh: &Pengguna, isian: [&str; 3]) -> TestResponse {
    let [santri, desa, rt] = isian;
    let url = format!("/santri/{santri}/domisili/koreksi");
    app.post(&url)
        .from(&url)
        .acting_as(oleh)
        .form([("kode_desa", desa), ("rt", rt)])
        .await
}

/// Riwayat domisili berurutan dari yang lama: desa, RT, berlaku sejak, berlaku sampai.
async fn riwayat() -> laravel::Result<Vec<String>> {
    let baris = db::query!(
        "SELECT concat_ws(' ', kode_desa, rt, berlaku_sejak, berlaku_sampai) AS isi
         FROM domisili ORDER BY berlaku_sejak"
    )
    .select()
    .await?;
    baris.iter().map(|b| b.try_get("isi")).collect()
}

async fn jumlah_log(aksi: &str, santri: &str) -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM log_aktivitas
         WHERE aksi = {aksi} AND entitas = 'santri' AND entitas_id = {santri}::uuid"
    )
    .scalar()
    .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn san_04_pindah_menambah_riwayat_dan_tercatat_di_log(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    pindah(&app, &admin, [&santri, "2026-12-15", KAUMAN, "4"])
        .await
        .assert_redirect_to(format!("/santri/{santri}"));

    assert_eq!(
        riwayat().await?,
        [
            "3507012001 1 2026-12-06 2026-12-14",
            "3573011001 4 2026-12-15",
        ]
    );
    assert_eq!(jumlah_log("domisili_dipindah", &santri).await?, 1);
    Ok(())
}

#[laravel::test]
async fn san_04_ringkasan_menampilkan_riwayat_domisili(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;
    pindah(&app, &admin, [&santri, "2026-12-15", KAUMAN, "4"])
        .await
        .assert_redirect_to(format!("/santri/{santri}"));

    app.get(format!("/santri/{santri}"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("santri.riwayatDomisili", 2)
        .equals("santri.riwayatDomisili.0.domisili.desa", "Kauman")
        .equals("santri.riwayatDomisili.1.berlakuSampai", "2026-12-14");
    Ok(())
}

#[laravel::test]
async fn san_04_koreksi_mengubah_domisili_terkini_tanpa_riwayat_baru(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    koreksi(&app, &admin, [&santri, TULUNGREJO, "7"])
        .await
        .assert_redirect_to(format!("/santri/{santri}"));

    assert_eq!(riwayat().await?, ["3507012001 7 2026-12-06"]);
    assert_eq!(jumlah_log("alamat_dikoreksi", &santri).await?, 1);
    Ok(())
}

#[laravel::test]
async fn san_04_isian_salah_kembali_ke_formulir_tanpa_perubahan(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    pindah(&app, &admin, [&santri, "2026-12-21", KAUMAN, "12a"])
        .await
        .assert_redirect_back_with_errors(&["tanggal_pindah", "rt"]);
    pindah(&app, &admin, [&santri, "2026-12-06", KAUMAN, "1"])
        .await
        .assert_redirect_back_with_errors(&["tanggal_pindah"]);

    assert_eq!(riwayat().await?, ["3507012001 1 2026-12-06"]);
    assert_eq!(jumlah_log("domisili_dipindah", &santri).await?, 0);
    Ok(())
}

#[laravel::test]
async fn san_04_dpd_memindahkan_santri_ke_luar_wilayah_lalu_tidak_melihatnya(
    app: Application,
) -> laravel::Result<()> {
    let (_, santri) = santri_terdaftar(&app).await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;

    pindah(&app, &malang, [&santri, "2026-12-20", KAUMAN, "1"])
        .await
        .assert_redirect_to("/santri/cari");

    let url = format!("/santri/{santri}");
    app.get(&url).acting_as(&malang).await.assert_not_found();
    let kota = buat_dpd("dpd.kota", "3573").await?;
    app.get(&url).acting_as(&kota).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn san_04_dpd_tidak_boleh_mengoreksi_ke_kabkota_lain(
    app: Application,
) -> laravel::Result<()> {
    let (_, santri) = santri_terdaftar(&app).await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;

    koreksi(&app, &malang, [&santri, KAUMAN, "1"])
        .await
        .assert_redirect_back_with_errors(&["kode_desa"]);

    assert_eq!(riwayat().await?, ["3507012001 1 2026-12-06"]);
    Ok(())
}

#[laravel::test]
async fn auth_03_dpd_lain_tidak_bisa_mengubah_domisili_santri(
    app: Application,
) -> laravel::Result<()> {
    let (_, santri) = santri_terdaftar(&app).await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;

    for halaman in ["pindah", "koreksi"] {
        let url = format!("/santri/{santri}/domisili/{halaman}");
        app.get(&url).acting_as(&kota).await.assert_not_found();
    }
    pindah(&app, &kota, [&santri, "2026-12-20", KAUMAN, "1"])
        .await
        .assert_not_found();
    koreksi(&app, &kota, [&santri, KAUMAN, "1"])
        .await
        .assert_not_found();
    assert_eq!(riwayat().await?, ["3507012001 1 2026-12-06"]);
    Ok(())
}

#[laravel::test]
async fn san_04_formulir_koreksi_terisi_domisili_terkini(app: Application) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;

    app.get(format!("/santri/{santri}/domisili/koreksi"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("santri/KoreksiAlamat")
        .equals("isian.kodeDesa", TULUNGREJO)
        .equals("isian.rt", "1")
        .equals("wilayah.terpilih.kecamatan", "350701")
        .has_count("wilayah.desa", 1);
    Ok(())
}

#[laravel::test]
async fn priv_01_pilihan_wilayah_dibaca_dari_header_bukan_dari_url(
    app: Application,
) -> laravel::Result<()> {
    let (admin, santri) = santri_terdaftar(&app).await?;
    let url = format!("/santri/{santri}/domisili/pindah");

    app.get(&url)
        .acting_as(&admin)
        .header("x-pilihan-wilayah", "35,3573,357301")
        .await
        .assert_inertia()
        .equals("wilayah.terpilih.kecamatan", "357301")
        .has_count("wilayah.desa", 1);
    app.get(format!("{url}?provinsi=35&kabkota=3573&kecamatan=357301"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("wilayah.desa", 0);
    Ok(())
}
