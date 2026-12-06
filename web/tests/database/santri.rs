use app::bersama::KodeKesalahan;
use laravel::db;
use laravel::testing::prelude::*;

use app::features::santri::domain::TanggalDaftar;
use app::features::santri::infrastructure::RepositoriUrutanNomorDatabase;
use app::features::santri::use_cases::BuatNomorSantri;
use app::features::wilayah::domain::KodeWilayah;

use crate::bantuan::siapkan_kabkota;

/// Kabupaten Malang (3507) dari `siapkan_kabkota`, ditambah Kota Malang (3573).
async fn siapkan_dua_kabkota() -> laravel::Result<()> {
    siapkan_kabkota().await?;
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES ('3573', 'Kota Malang', 'kabkota', '35', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn nomor(hari: u8, kode_dpd: &str) -> laravel::Result<String> {
    let tanggal = TanggalDaftar::dari(2026, 12, hari)?;
    let kode_dpd = KodeWilayah::dari(kode_dpd)?;
    let nomor = BuatNomorSantri::new(RepositoriUrutanNomorDatabase)
        .jalankan(&tanggal, &kode_dpd)
        .await?;
    Ok(nomor.nilai().to_owned())
}

#[laravel::test]
async fn san_02_urutan_berlanjut_dan_terpisah_per_tanggal_dan_dpd(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_dua_kabkota().await?;

    assert_eq!(nomor(6, "3507").await?, "2612063507001");
    assert_eq!(nomor(6, "3507").await?, "2612063507002");
    assert_eq!(nomor(6, "3573").await?, "2612063573001");
    assert_eq!(nomor(7, "3507").await?, "2612073507001");
    Ok(())
}

#[laravel::test]
async fn san_02_permintaan_bersamaan_mendapat_urutan_berbeda_tanpa_celah(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_kabkota().await?;

    let hasil = tokio::join!(
        nomor(6, "3507"),
        nomor(6, "3507"),
        nomor(6, "3507"),
        nomor(6, "3507"),
        nomor(6, "3507"),
    );

    let mut urutan = [hasil.0?, hasil.1?, hasil.2?, hasil.3?, hasil.4?].map(|n| n[10..].to_owned());
    urutan.sort();
    assert_eq!(urutan, ["001", "002", "003", "004", "005"]);
    Ok(())
}

#[laravel::test]
async fn san_02_pendaftaran_yang_dibatalkan_tidak_meninggalkan_celah(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_kabkota().await?;

    let batal: laravel::Result<()> = db::transaction(async |_| {
        nomor(6, "3507").await?;
        Err(laravel::Error::msg("penyimpanan santri gagal"))
    })
    .await;

    assert!(batal.is_err());
    assert_eq!(nomor(6, "3507").await?, "2612063507001");
    Ok(())
}

/// Kode kesalahan bila nomor gagal dibuat, untuk 6 Desember 2026 di Kabupaten Malang.
async fn kode_gagal_6_desember() -> laravel::Result<Option<&'static str>> {
    let (tanggal, kode_dpd) = (
        TanggalDaftar::dari(2026, 12, 6)?,
        KodeWilayah::dari("3507")?,
    );
    let hasil = BuatNomorSantri::new(RepositoriUrutanNomorDatabase)
        .jalankan(&tanggal, &kode_dpd)
        .await;
    Ok(hasil.err().map(|galat| galat.kode()))
}

#[laravel::test]
async fn san_02_menolak_setelah_urutan_999_tanpa_membatalkan_transaksi(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    db::query!(
        "INSERT INTO urutan_nomor_santri (tanggal, kode_dpd, terakhir)
         VALUES ('2026-12-06', '3507', 999)"
    )
    .insert()
    .await?;

    assert_eq!(kode_gagal_6_desember().await?, Some("urutan_nomor_habis"));
    assert_eq!(nomor(7, "3507").await?, "2612073507001");
    Ok(())
}

#[laravel::test]
async fn san_02_database_menolak_kode_yang_bukan_kabkota(_app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;

    let provinsi = db::query!(
        "INSERT INTO urutan_nomor_santri (tanggal, kode_dpd, terakhir)
         VALUES ('2026-12-06', '35', 1)"
    )
    .insert()
    .await;

    assert!(provinsi.is_err_and(|galat| db::is_check_violation(&galat)));
    Ok(())
}
