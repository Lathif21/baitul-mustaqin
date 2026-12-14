//! KED-04, D-85: Admin mengoreksi waktu masuk dan keluar kedatangan dengan alasan wajib. Nilai lama
//! dan baru tersimpan permanen, kedatangan tidak boleh tumpang tindih, dan pos menarik koreksinya.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};

/// Santri dan kedatangan sintetis di `fixtures/aksi/`: masuk 1 Desember 08.00 WIB, keluar 12
/// Desember 08.00 WIB. Jam aplikasi 13 Desember 09.30 WIB.
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";
const KEDATANGAN: &str = "0193f3a0-0000-7000-8000-000000000a01";

/// Waktu keluar dimundurkan satu setengah jam, dengan alasan berspasi di tepi.
const KELUAR_0930: [&str; 3] = [
    "2026-12-01T08:00",
    "2026-12-12T09:30",
    " Jam pos terlambat. ",
];
const KELUAR_0930_UTC: &str = "2026-12-01 01:00 / 2026-12-12 02:30";

/// Isian yang ditolak beserta isian yang diberi pesan: keluar sebelum masuk, alasan kosong, dan
/// waktu di masa depan.
const ISIAN_SALAH: [([&str; 3], &str); 3] = [
    (
        ["2026-12-01T08:00", "2026-12-01T07:00", "Alasan."],
        "waktu_keluar",
    ),
    (["2026-12-01T07:00", "2026-12-12T08:00", "  "], "alasan"),
    (
        ["2026-12-31T07:00", "2026-12-31T08:00", "Alasan."],
        "waktu_masuk",
    ),
];

async fn siapkan_kedatangan_selesai(app: &Application) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let satu = contoh_bernama("scan_keluar", "kedatangan_tidak_aktif")?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(siap)
}

/// Kirim formulir koreksi `(waktu masuk, waktu keluar, alasan)`, waktu dalam WIB.
async fn koreksi(app: &Application, oleh: &Pengguna, isian: [&str; 3]) -> TestResponse {
    let [masuk, keluar, alasan] = isian;
    app.post(format!("/kedatangan/{KEDATANGAN}/koreksi"))
        .acting_as(oleh)
        .form([
            ("waktu_masuk", masuk),
            ("waktu_keluar", keluar),
            ("alasan", alasan),
        ])
        .await
}

/// Waktu masuk dan keluar kedatangan contoh dalam UTC.
async fn waktu_kedatangan() -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT to_char(waktu_masuk AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI') || ' / '
                || to_char(waktu_keluar AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI')
         FROM kedatangan WHERE id = {KEDATANGAN}::uuid"
    )
    .scalar()
    .await
}

async fn halaman_koreksi(app: &Application, oleh: &Pengguna) -> laravel::inertia::AssertablePage {
    let halaman = app
        .get(format!("/kedatangan/{KEDATANGAN}/koreksi"))
        .acting_as(oleh);
    let halaman = halaman.await.assert_inertia();
    halaman.component("kedatangan/Koreksi");
    halaman
}

/// Entitas log koreksi; alasan kosong agar alasan koreksi tidak masuk log.
async fn log_koreksi() -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT entitas_id FROM log_aktivitas
         WHERE aksi = 'kedatangan_dikoreksi' AND entitas = 'kedatangan' AND alasan IS NULL"
    )
    .scalar()
    .await
}

/// Benar bila kedatangan contoh dan santrinya berubah pada waktu itu, sehingga pos menariknya.
async fn is_tertarik_ulang(waktu: &str) -> laravel::Result<bool> {
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM kedatangan k JOIN santri s ON s.id = k.santri_id
         WHERE k.id = {KEDATANGAN}::uuid
           AND k.updated_at = {waktu}::timestamptz AND s.updated_at = {waktu}::timestamptz"
    )
    .scalar()
    .await?;
    Ok(jumlah == Some(1))
}

/// Kedatangan kedua santri contoh, 12 Desember 10.00 sampai 13 Desember 07.00 WIB.
async fn kedatangan_kedua() -> laravel::Result<()> {
    db::query!(
        "WITH izin_baru AS (
            INSERT INTO izin SELECT (jsonb_populate_record(NULL::izin, to_jsonb(i)
                || jsonb_build_object('id', '0193f3a0-0000-7000-8000-000000000699'))).*
            FROM izin i LIMIT 1 RETURNING id)
         INSERT INTO kedatangan SELECT (jsonb_populate_record(NULL::kedatangan, to_jsonb(k)
                || jsonb_build_object('id', '0193f3a0-0000-7000-8000-000000000a99',
                                      'izin_id', (SELECT id FROM izin_baru),
                                      'waktu_masuk', '2026-12-12T10:00:00+07:00',
                                      'waktu_keluar', '2026-12-13T07:00:00+07:00'))).*
         FROM kedatangan k WHERE k.id = {KEDATANGAN}::uuid"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test]
async fn ked_04_admin_mengoreksi_waktu_keluar_dan_nilai_lama_tersimpan(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan_kedatangan_selesai(&app).await?;

    koreksi(&app, &siap.admin, KELUAR_0930)
        .await
        .assert_redirect_to(format!("/santri/{SANTRI}"));

    let waktu = waktu_kedatangan().await?;
    assert_eq!(waktu.as_deref(), Some(KELUAR_0930_UTC));
    halaman_koreksi(&app, &siap.admin)
        .await
        .equals("kedatangan.waktuKeluar", "2026-12-12T02:30:00Z")
        .has_count("koreksi", 1)
        .equals("koreksi.0.kolom", "waktu_keluar")
        .equals("koreksi.0.nilaiLama", "2026-12-12T01:00:00Z")
        .equals("koreksi.0.nilaiBaru", "2026-12-12T02:30:00Z")
        .equals("koreksi.0.alasan", "Jam pos terlambat.")
        .equals("koreksi.0.oleh", "admin.pos");
    Ok(())
}

/// Koreksi tercatat di log dengan ID kedatangan saja, dan pos menarik kedatangan serta santrinya.
#[laravel::test]
async fn ked_04_koreksi_tercatat_di_log_dan_ikut_tersinkron(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan_kedatangan_selesai(&app).await?;
    app.travel_to("2026-12-14T02:30:00Z".parse::<laravel::time::Timestamp>()?);

    koreksi(
        &app,
        &siap.admin,
        ["2026-12-01T07:45", "2026-12-12T08:00", "Salah jam."],
    )
    .await
    .assert_redirect_to(format!("/santri/{SANTRI}"));

    assert_eq!(log_koreksi().await?.as_deref(), Some(KEDATANGAN));
    assert!(is_tertarik_ulang("2026-12-14T02:30:00Z").await?);
    Ok(())
}

#[laravel::test]
async fn ked_04_kedatangan_yang_tumpang_tindih_ditolak(app: Application) -> laravel::Result<()> {
    let siap = siapkan_kedatangan_selesai(&app).await?;
    kedatangan_kedua().await?;

    koreksi(
        &app,
        &siap.admin,
        ["2026-12-01T08:00", "2026-12-12T12:00", "Keluar siang."],
    )
    .await
    .assert_invalid(&["waktu_masuk"]);

    let waktu = waktu_kedatangan().await?;
    assert_eq!(
        waktu.as_deref(),
        Some("2026-12-01 01:00 / 2026-12-12 01:00")
    );
    Ok(())
}

#[laravel::test]
async fn ked_04_waktu_keluar_sebelum_masuk_dan_alasan_kosong_ditolak(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan_kedatangan_selesai(&app).await?;

    for (isian, kolom) in ISIAN_SALAH {
        koreksi(&app, &siap.admin, isian)
            .await
            .assert_invalid(&[kolom]);
    }

    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM koreksi_kedatangan")
        .scalar()
        .await?;
    assert_eq!(jumlah, Some(0));
    Ok(())
}

#[laravel::test]
async fn auth_04_dpd_tidak_bisa_mengoreksi_kedatangan(app: Application) -> laravel::Result<()> {
    siapkan_kedatangan_selesai(&app).await?;
    let dpd = Pengguna::first_where(Pengguna::username.eq("dpd.malang")).await?;
    let dpd = dpd.or_abort(404)?;

    app.get(format!("/kedatangan/{KEDATANGAN}/koreksi"))
        .acting_as(&dpd)
        .await
        .assert_forbidden();
    koreksi(
        &app,
        &dpd,
        ["2026-12-01T07:00", "2026-12-12T08:00", "Alasan."],
    )
    .await
    .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn ked_04_kedatangan_yang_tidak_ada_404(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;

    koreksi(
        &app,
        &siap.admin,
        ["2026-12-01T07:00", "2026-12-12T08:00", "Alasan."],
    )
    .await
    .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn ked_04_database_menolak_koreksi_tanpa_alasan(app: Application) -> laravel::Result<()> {
    let siap = siapkan_kedatangan_selesai(&app).await?;
    let oleh = siap.admin.id.to_string();

    let hasil = db::query!(
        "INSERT INTO koreksi_kedatangan (id, kedatangan_id, kolom, nilai_lama, nilai_baru, alasan,
                                         oleh, created_at, updated_at)
         VALUES (gen_random_uuid(), {KEDATANGAN}::uuid, 'waktu_masuk', now(),
                 now() - interval '1 hour', ' ', {oleh}::uuid, now(), now())"
    )
    .insert()
    .await;

    assert!(hasil.is_err_and(|galat| db::is_check_violation(&galat)));
    Ok(())
}
