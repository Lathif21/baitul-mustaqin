//! IZN-01 dan D-73: penerbitan izin membaca kedatangan dari sistem, sehingga santri yang sedang
//! di pondok ditolak dan peringatan jeda dihitung dari scan keluar terakhir.

use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

use app::features::akun::infrastructure::Pengguna;

use crate::aksi_scan::{contoh_bernama, jalankan, siapkan};

/// Santri sintetis di contoh aksi pos (`fixtures/aksi/`), berdomisili di Kab. Malang (3507).
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";

async fn kirim_contoh(app: &Application, jenis: &str, nama: &str) -> laravel::Result<()> {
    let siap = siapkan(app).await?;
    let satu = contoh_bernama(jenis, nama)?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(())
}

async fn dpd_malang() -> laravel::Result<Pengguna> {
    Pengguna::query()
        .filter(Pengguna::username.eq("dpd.malang"))
        .first_or_fail()
        .await
}

async fn formulir_pada(app: &Application, waktu: &str) -> laravel::Result<TestResponse> {
    app.travel_to(waktu.parse::<Timestamp>()?);
    let dpd = dpd_malang().await?;
    Ok(app
        .get(format!("/santri/{SANTRI}/izin"))
        .acting_as(&dpd)
        .await)
}

const DI_PONDOK: &str = "Santri sedang di pondok. Izin baru bisa terbit setelah scan keluar.";

async fn terbitkan(app: &Application) -> laravel::Result<TestResponse> {
    let formulir = format!("/santri/{SANTRI}/izin");
    let dpd = dpd_malang().await?;
    Ok(app.post(&formulir).from(&formulir).acting_as(&dpd).await)
}

#[laravel::test]
async fn izn_01_menolak_santri_yang_sedang_di_pondok(app: Application) -> laravel::Result<()> {
    kirim_contoh(
        &app,
        "scan_masuk",
        "diterima_dengan_penitipan_dan_jenis_barang_alias",
    )
    .await?;

    formulir_pada(&app, "2026-12-14T02:00:00Z")
        .await?
        .assert_inertia()
        .equals("izin.penolakan.kode", "santri_di_pondok");
    terbitkan(&app)
        .await?
        .assert_session_has("galat", DI_PONDOK);
    Ok(())
}

/// Keluar 13 Desember 2026 WIB: jeda sebulan (D-20) baru terpenuhi 13 Januari 2027.
#[laravel::test]
async fn izn_01_memperingatkan_jeda_dari_scan_keluar_terakhir(
    app: Application,
) -> laravel::Result<()> {
    kirim_contoh(
        &app,
        "scan_keluar",
        "keluar_sebelum_seminggu_dengan_alasan_diterima",
    )
    .await?;

    formulir_pada(&app, "2026-12-14T02:00:00Z")
        .await?
        .assert_inertia()
        .equals("izin.penolakan", Value::Null)
        .equals("bolehMasuk", "2027-01-13");
    Ok(())
}
