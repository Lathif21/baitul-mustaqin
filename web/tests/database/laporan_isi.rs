//! LAP-01 s.d. LAP-03 (D-88): isi yang dibaca repositori laporan dari PostgreSQL.

use laravel::testing::prelude::*;

use app::bersama::Tanggal;
use app::features::akun::domain::CakupanWilayah;
use app::features::kedatangan::domain::RentangWaktu;
use app::features::laporan::domain::{
    FilterDaerah, KueriDaerah, Periode, RepositoriLaporanDaerah, RepositoriLaporanPenitipan,
    RepositoriLaporanPusat, SantriDaerah,
};
use app::features::laporan::infrastructure::{
    RepositoriLaporanDaerahDatabase, RepositoriLaporanPenitipanDatabase,
    RepositoriLaporanPusatDatabase,
};
use app::features::wilayah::domain::KodeWilayah;

use crate::aksi_scan::{contoh_bernama, jalankan, siapkan};

async fn santri_masuk(app: &Application) -> laravel::Result<()> {
    let siap = siapkan(app).await?;
    let nama = "diterima_dengan_penitipan_dan_jenis_barang_alias";
    let satu = contoh_bernama("scan_masuk", nama)?;
    jalankan(app, &siap, &satu).await?.assert_ok();
    Ok(())
}

fn minggu(tahun: i32, bulan: u8, hari: u8) -> laravel::Result<Periode> {
    Ok(Periode::Mingguan(Tanggal::dari(tahun, bulan, hari)?))
}

#[laravel::test]
async fn lap_01_kedatangan_dalam_minggu_dengan_kamar_dan_urutan(
    app: Application,
) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    let repositori = RepositoriLaporanPusatDatabase;

    let isi = repositori
        .kedatangan(&minggu(2026, 12, 10)?.rentang())
        .await?;
    let minggu_lalu = repositori
        .kedatangan(&minggu(2026, 12, 3)?.rentang())
        .await?;

    assert_eq!(isi.len(), 1);
    assert_eq!(isi[0].nomor_kamar, "A-01");
    assert_eq!(isi[0].nama_kabkota, "Kabupaten Malang");
    assert_eq!(isi[0].ke_di_sistem, 1);
    assert!(minggu_lalu.is_empty());
    Ok(())
}

/// Santri 3507 untuk Admin; tanpa rentang berarti semua santri dengan domisili terkini di sana.
async fn santri_3507(rentang: Option<RentangWaktu>) -> laravel::Result<Vec<SantriDaerah>> {
    let cakupan = CakupanWilayah::Semua;
    let filter = FilterDaerah::baru(vec![KodeWilayah::dari("3507")?], &cakupan)?;
    let kueri = KueriDaerah {
        filter: &filter,
        rentang,
        cakupan: &cakupan,
    };
    Ok(RepositoriLaporanDaerahDatabase.santri(&kueri).await?)
}

#[laravel::test]
async fn lap_02_santri_kabkota_dengan_dan_tanpa_rentang(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;

    let semua = santri_3507(None).await?;
    let dalam = santri_3507(Some(minggu(2026, 12, 10)?.rentang())).await?;
    let di_luar = santri_3507(Some(minggu(2026, 12, 3)?.rentang())).await?;

    assert_eq!((semua.len(), dalam.len(), di_luar.len()), (1, 1, 0));
    assert_eq!(dalam[0].jumlah_di_sistem, 1);
    assert!(dalam[0].masuk_terakhir.is_some());
    Ok(())
}

#[laravel::test]
async fn lap_03_loker_terisi_dan_penitipan_dengan_barang(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    let repositori = RepositoriLaporanPenitipanDatabase;

    let loker = repositori.loker().await?;
    let penitipan = repositori
        .penitipan(&minggu(2026, 12, 10)?.rentang())
        .await?;

    let kode: Vec<_> = loker.iter().map(|satu| satu.kode.as_str()).collect();
    assert_eq!(kode, ["PA-901", "PI-901"]);
    assert!(loker[0].pemakai.is_some() && loker[1].pemakai.is_none());
    assert_eq!(penitipan.len(), 1);
    let jumlah: Vec<_> = penitipan[0].barang.iter().map(|satu| satu.jumlah).collect();
    assert_eq!(jumlah.iter().sum::<u32>(), 3);
    Ok(())
}

/// Data pribadi dihapus atas permintaan (D-101): baris santri dikosongkan dan dihapus lunak.
async fn hapus_data_pribadi() -> laravel::Result<()> {
    laravel::db::query!(
        "UPDATE santri SET nama = 'Data dihapus', deleted_at = now(),
             data_pribadi_dihapus_at = now()"
    )
    .update()
    .await?;
    Ok(())
}

/// Santri digabung ke santri lain (D-72): hanya dihapus lunak.
async fn gabungkan() -> laravel::Result<()> {
    laravel::db::query!("UPDATE santri SET deleted_at = now()")
        .update()
        .await?;
    Ok(())
}

#[laravel::test]
async fn d_102_laporan_pusat_menghitung_santri_dihapus_tanpa_nomor(
    app: Application,
) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    hapus_data_pribadi().await?;

    let isi = RepositoriLaporanPusatDatabase
        .kedatangan(&minggu(2026, 12, 10)?.rentang())
        .await?;

    assert_eq!(isi.len(), 1);
    assert_eq!(
        (isi[0].nomor_santri.as_deref(), isi[0].nama.as_str()),
        (None, "Data dihapus")
    );
    Ok(())
}

#[laravel::test]
async fn d_102_laporan_daerah_menghitung_santri_dihapus_tanpa_nomor(
    app: Application,
) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    hapus_data_pribadi().await?;

    let semua = santri_3507(None).await?;
    let dalam = santri_3507(Some(minggu(2026, 12, 10)?.rentang())).await?;

    assert_eq!((semua.len(), dalam.len()), (1, 1));
    assert!(semua[0].nomor_santri.is_none() && dalam[0].nomor_santri.is_none());
    Ok(())
}

#[laravel::test]
async fn d_102_laporan_penitipan_menghitung_santri_dihapus_tanpa_nomor(
    app: Application,
) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    hapus_data_pribadi().await?;
    let repositori = RepositoriLaporanPenitipanDatabase;

    let loker = repositori.loker().await?;
    let penitipan = repositori
        .penitipan(&minggu(2026, 12, 10)?.rentang())
        .await?;

    let pemakai = loker[0]
        .pemakai
        .as_ref()
        .map(|satu| satu.nomor_santri.clone());
    assert_eq!(pemakai, Some(None));
    assert_eq!(penitipan.len(), 1);
    assert!(penitipan[0].nomor_santri.is_none());
    Ok(())
}

#[laravel::test]
async fn d_102_santri_digabung_tetap_tidak_dihitung(app: Application) -> laravel::Result<()> {
    santri_masuk(&app).await?;
    gabungkan().await?;
    let rentang = minggu(2026, 12, 10)?.rentang();

    let pusat = RepositoriLaporanPusatDatabase.kedatangan(&rentang).await?;
    let daerah = santri_3507(None).await?;
    let penitipan = RepositoriLaporanPenitipanDatabase
        .penitipan(&rentang)
        .await?;

    assert!(pusat.is_empty() && daerah.is_empty() && penitipan.is_empty());
    Ok(())
}
