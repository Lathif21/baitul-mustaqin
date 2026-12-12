//! SAN-07, OP-10, D-72: calon duplikat dicatat saat santri dibuat, dibatasi cakupan, dan hanya
//! Admin yang menggabungkan atau menyatakannya bukan duplikat.

use laravel::db;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::bantuan::buat_admin;
use crate::pendaftaran_santri::{NIK, buat_dpd, daftarkan, pagi_ini, siapkan_wilayah};
use crate::simpan_impor::{admin_siap_menyimpan, simpan};

/// Santri data lama sintetis di Kab. Malang, bernama dan lahir sama dengan santri yang
/// didaftarkan `daftarkan`, tanpa NIK, dengan satu baris impor yang menunjuknya.
async fn santri_lama(admin: &Pengguna, identitas_lama: Option<&str>) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    db::query!(
        "INSERT INTO santri (id, nama, jenis_kelamin, tanggal_lahir, nomor_lama,
                             nomor_identitas_lama, created_at, updated_at)
         VALUES ({id}::uuid, 'AHMAD  sintetis', 'L', DATE '1999-03-12', '17', {identitas_lama},
                 now(), now())"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO domisili (id, santri_id, kode_kabkota, berlaku_sejak, created_at, updated_at)
         VALUES (gen_random_uuid(), {id}::uuid, '3507', DATE '2020-01-01', now(), now())"
    )
    .insert()
    .await?;
    baris_impor(admin, &id).await?;
    Ok(id)
}

async fn baris_impor(admin: &Pengguna, santri_id: &str) -> laravel::Result<()> {
    let oleh = admin.id.to_string();
    db::query!(
        "WITH b AS (
            INSERT INTO impor_batch (id, nama_file, oleh, status, created_at, updated_at)
            VALUES (gen_random_uuid(), 'sintetis.xlsx', {oleh}::uuid, 'selesai', now(), now())
            RETURNING id)
         INSERT INTO impor_baris (id, batch_id, nomor_baris, status, santri_id, created_at,
                                  updated_at)
         SELECT gen_random_uuid(), id, 2, 'baru', {santri_id}::uuid, now(), now() FROM b"
    )
    .insert()
    .await?;
    Ok(())
}

/// Admin, santri lama, lalu santri web yang sama didaftarkan Admin.
async fn pasangan_tercatat(app: &Application) -> laravel::Result<(Pengguna, String, String)> {
    siapkan_wilayah().await?;
    pagi_ini(app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    let lama = santri_lama(&admin, None).await?;
    daftarkan(app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");
    Ok((admin, lama, id_calon().await?))
}

async fn id_calon() -> laravel::Result<String> {
    let id: Option<String> = db::query!("SELECT id::text FROM calon_duplikat")
        .scalar()
        .await?;
    id.ok_or_else(|| laravel::Error::msg("calon duplikat tidak tercatat"))
}

async fn kolom_calon(kolom: &str) -> laravel::Result<Option<String>> {
    let nilai: Option<String> = match kolom {
        "alasan" => {
            db::query!("SELECT alasan FROM calon_duplikat")
                .scalar()
                .await?
        }
        _ => {
            db::query!("SELECT status FROM calon_duplikat")
                .scalar()
                .await?
        }
    };
    Ok(nilai)
}

/// "a" bila santri itu tersimpan sebagai santri A pasangan, selain itu "b".
async fn pilihan_untuk(santri_id: &str) -> laravel::Result<&'static str> {
    let a: Option<bool> = db::query!("SELECT santri_a_id = {santri_id}::uuid FROM calon_duplikat")
        .scalar()
        .await?;
    Ok(if a.unwrap_or_default() { "a" } else { "b" })
}

/// Keputusan: (ID pasangan, "a" atau "b").
async fn gabung(app: &Application, oleh: &Pengguna, keputusan: (&str, &str)) -> TestResponse {
    let (calon, pilihan) = keputusan;
    let url = format!("/santri/duplikat/{calon}");
    app.post(format!("{url}/gabung"))
        .from(&url)
        .acting_as(oleh)
        .form([("dipertahankan", pilihan)])
        .await
}

#[laravel::test]
async fn san_07_pendaftaran_mencatat_nama_dan_tanggal_lahir_sama(
    app: Application,
) -> laravel::Result<()> {
    let (admin, _, calon) = pasangan_tercatat(&app).await?;

    assert_eq!(
        kolom_calon("alasan").await?.as_deref(),
        Some("nama_tanggal_lahir")
    );
    app.get("/santri/duplikat")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("santri/Duplikat")
        .has_count("pasangan", 1)
        .equals("pasangan.0.id", calon);
    Ok(())
}

#[laravel::test]
async fn san_07_nik_sama_dengan_identitas_lama_santri_lain(
    app: Application,
) -> laravel::Result<()> {
    siapkan_wilayah().await?;
    pagi_ini(&app)?;
    storage::fake("local")?;
    let admin = buat_admin("admin.uji").await?;
    santri_lama(&admin, Some(NIK)).await?;
    db::query!("UPDATE santri SET tanggal_lahir = NULL")
        .update()
        .await?;

    daftarkan(&app, &admin, "3507012001")
        .await
        .assert_redirect_to("/santri/baru");

    assert_eq!(kolom_calon("alasan").await?.as_deref(), Some("nik"));
    Ok(())
}

#[laravel::test]
async fn san_07_dpd_hanya_melihat_pasangan_di_wilayahnya(app: Application) -> laravel::Result<()> {
    let (_, _, calon) = pasangan_tercatat(&app).await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;
    let kota = buat_dpd("dpd.kota", "3573").await?;

    let daftar = |dpd| app.get("/santri/duplikat").acting_as(dpd);
    daftar(&malang)
        .await
        .assert_inertia()
        .has_count("pasangan", 1);
    daftar(&kota)
        .await
        .assert_inertia()
        .has_count("pasangan", 0);
    let url = format!("/santri/duplikat/{calon}");
    app.get(&url).acting_as(&kota).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn san_07_dpd_tidak_boleh_memutuskan(app: Application) -> laravel::Result<()> {
    let (_, lama, calon) = pasangan_tercatat(&app).await?;
    let malang = buat_dpd("dpd.malang", "3507").await?;

    app.get(format!("/santri/duplikat/{calon}"))
        .acting_as(&malang)
        .await
        .assert_inertia()
        .equals("bolehMemutuskan", false);
    let pilihan = pilihan_untuk(&lama).await?;
    gabung(&app, &malang, (&calon, pilihan))
        .await
        .assert_forbidden();
    Ok(())
}

/// NIK dan tempat lahir santri aktif itu, dalam satu teks.
async fn nik_dan_tempat_lahir(santri_id: &str) -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT nik::text || ' ' || tempat_lahir FROM santri
         WHERE id = {santri_id}::uuid AND deleted_at IS NULL"
    )
    .scalar()
    .await
}

/// Santri terhapus lunak yang nomornya tetap tersimpan (tidak dipakai ulang).
async fn jumlah_terhapus_bernomor() -> laravel::Result<Option<i64>> {
    db::query!(
        "SELECT count(*) FROM santri WHERE deleted_at IS NOT NULL AND nomor_santri IS NOT NULL"
    )
    .scalar()
    .await
}

#[laravel::test]
async fn san_07_gabung_menghapus_lunak_dan_melengkapi_santri_terpilih(
    app: Application,
) -> laravel::Result<()> {
    let (admin, lama, calon) = pasangan_tercatat(&app).await?;
    let pilihan = pilihan_untuk(&lama).await?;

    gabung(&app, &admin, (&calon, pilihan))
        .await
        .assert_redirect_to(format!("/santri/{lama}"));

    assert_eq!(
        nik_dan_tempat_lahir(&lama).await?,
        Some(format!("{NIK} Malang"))
    );
    assert_eq!(jumlah_terhapus_bernomor().await?, Some(1));
    assert_eq!(kolom_calon("status").await?.as_deref(), Some("digabung"));
    Ok(())
}

#[laravel::test]
async fn san_07_gabung_tercatat_di_log_dan_tidak_bisa_diulang(
    app: Application,
) -> laravel::Result<()> {
    let (admin, lama, calon) = pasangan_tercatat(&app).await?;
    let pilihan = pilihan_untuk(&lama).await?;
    gabung(&app, &admin, (&calon, pilihan)).await;

    let log: Option<String> =
        db::query!("SELECT entitas_id::text FROM log_aktivitas WHERE aksi = 'santri_digabung'")
            .scalar()
            .await?;
    assert_eq!(log, Some(lama));
    gabung(&app, &admin, (&calon, pilihan))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn san_07_bukan_duplikat_menutup_pasangan(app: Application) -> laravel::Result<()> {
    let (admin, _, calon) = pasangan_tercatat(&app).await?;

    app.post(format!("/santri/duplikat/{calon}/bukan-duplikat"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/santri/duplikat");

    assert_eq!(
        kolom_calon("status").await?.as_deref(),
        Some("bukan_duplikat")
    );
    app.get("/santri/duplikat")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("pasangan", 0);
    Ok(())
}

#[laravel::test]
async fn san_07_baris_impor_pindah_ke_santri_web_sebagai_diperbarui(
    app: Application,
) -> laravel::Result<()> {
    let (admin, lama, calon) = pasangan_tercatat(&app).await?;
    let pilihan_web = if pilihan_untuk(&lama).await? == "a" {
        "b"
    } else {
        "a"
    };

    gabung(&app, &admin, (&calon, pilihan_web)).await;

    let baris: Option<String> = db::query!(
        "SELECT r.status FROM impor_baris r JOIN santri s ON s.id = r.santri_id
         WHERE s.deleted_at IS NULL AND s.nomor_santri IS NOT NULL"
    )
    .scalar()
    .await?;
    assert_eq!(baris.as_deref(), Some("diperbarui"));
    Ok(())
}

#[laravel::test]
async fn san_07_simpan_impor_mencatat_calon_duplikat(app: Application) -> laravel::Result<()> {
    let (admin, batch) = admin_siap_menyimpan(&app).await?;
    db::query!(
        "INSERT INTO santri (id, nama, jenis_kelamin, tanggal_lahir, created_at, updated_at)
         VALUES (gen_random_uuid(), 'Ahmad Karangan', 'L', DATE '1999-03-12', now(), now())"
    )
    .insert()
    .await?;

    simpan(&app, &admin, &batch).await;

    assert_eq!(
        kolom_calon("alasan").await?.as_deref(),
        Some("nama_tanggal_lahir")
    );
    Ok(())
}
