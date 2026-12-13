//! SAN-05, KED-03, D-82: profil santri menampilkan status kedatangan dengan kedatangan di sistem,
//! kedatangan aktif dengan penitipannya, dan riwayat kedatangan, setelah pos mengirim scan masuk
//! dan scan keluar.

use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::features::akun::domain::CakupanWilayah;
use app::features::kedatangan::infrastructure::RepositoriRiwayatKedatanganDatabase;
use app::features::kedatangan::use_cases::LihatRiwayatKedatangan;
use app::features::wilayah::domain::KodeWilayah;

use crate::aksi_scan::{Siap, contoh_bernama, jalankan, siapkan};

/// Santri sintetis di contoh aksi pos (`fixtures/aksi/`).
const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";
const MASUK: [&str; 2] = [
    "scan_masuk",
    "diterima_dengan_penitipan_dan_jenis_barang_alias",
];
const KELUAR_AWAL: [&str; 2] = [
    "scan_keluar",
    "keluar_sebelum_seminggu_dengan_alasan_diterima",
];

async fn kirim_contoh(app: &Application, contoh: [&str; 2]) -> laravel::Result<Siap> {
    let siap = siapkan(app).await?;
    let satu = contoh_bernama(contoh[0], contoh[1])?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(siap)
}

/// Profil santri contoh yang dibuka Admin setelah pos mengirim aksi contoh itu.
async fn profil_setelah(app: &Application, contoh: [&str; 2]) -> laravel::Result<TestResponse> {
    let siap = kirim_contoh(app, contoh).await?;
    Ok(app
        .get(format!("/santri/{SANTRI}"))
        .acting_as(&siap.admin)
        .await)
}

#[laravel::test]
async fn san_05_kedatangan_aktif_tampil_dengan_kamar_dan_lama_tinggal(
    app: Application,
) -> laravel::Result<()> {
    profil_setelah(&app, MASUK)
        .await?
        .assert_inertia()
        .equals("santri.kedatangan.status", "Ke-1")
        .equals("santri.kedatangan.aktif.kamar", "A-01")
        .equals("santri.kedatangan.aktif.waktuMasuk", "2026-12-13T01:15:00Z")
        .equals("santri.kedatangan.aktif.lama.jam", 1)
        .has_count("santri.kedatangan.riwayat", 1)
        .equals("santri.kedatangan.riwayat.0.urutan", "Ke-1");
    Ok(())
}

#[laravel::test]
async fn san_05_kedatangan_aktif_membawa_loker_dan_barang_titipan(
    app: Application,
) -> laravel::Result<()> {
    let jawaban = profil_setelah(&app, MASUK).await?;

    jawaban
        .assert_inertia()
        .scope("santri.kedatangan.aktif.penitipan", |penitipan| {
            penitipan
                .equals("loker", "PA-901")
                .equals("dititipkanAt", "2026-12-13T01:15:00Z")
                .equals("barang.0.jenis", "Ponsel")
                .equals("barang.0.keterangan", "Warna hitam")
                .equals("barang.1.jumlah", 2)
        });
    Ok(())
}

#[laravel::test]
async fn san_05_kedatangan_yang_sudah_keluar_masuk_riwayat_dengan_alasan(
    app: Application,
) -> laravel::Result<()> {
    let jawaban = profil_setelah(&app, KELUAR_AWAL).await?;

    jawaban
        .assert_inertia()
        .equals("santri.kedatangan.aktif", Value::Null)
        .scope("santri.kedatangan.riwayat.0", |baris| {
            baris
                .equals("kamar", "A-01")
                .equals("waktuMasuk", "2026-12-10T01:00:00Z")
                .equals("alasanKeluarAwal", "Orang tua sakit")
                .equals("urutan", "Ke-1")
                .etc()
        });
    Ok(())
}

#[laravel::test]
async fn auth_03_kedatangan_santri_di_luar_wilayah_dpd_tidak_terbaca(
    app: Application,
) -> laravel::Result<()> {
    kirim_contoh(&app, MASUK).await?;
    let lihat = LihatRiwayatKedatangan::new(RepositoriRiwayatKedatanganDatabase);

    let wilayah_santri = CakupanWilayah::Kabkota(KodeWilayah::dari("3507")?);
    let wilayah_lain = CakupanWilayah::Kabkota(KodeWilayah::dari("3573")?);
    let terlihat = lihat.jalankan(SANTRI, &wilayah_santri).await?;
    let tersembunyi = lihat.jalankan(SANTRI, &wilayah_lain).await?;

    assert!(terlihat.aktif().is_some());
    assert!(tersembunyi.aktif().is_none());
    Ok(())
}
