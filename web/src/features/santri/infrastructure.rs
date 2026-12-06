use laravel::db;
use laravel::time::civil::Date;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{GagalAmbilUrutan, RepositoriUrutanNomor, TanggalDaftar};

pub struct RepositoriUrutanNomorDatabase;

impl RepositoriUrutanNomor for RepositoriUrutanNomorDatabase {
    async fn ambil_berikutnya(
        &self,
        tanggal: &TanggalDaftar,
        kode_dpd: &KodeWilayah,
    ) -> Result<u16, GagalAmbilUrutan> {
        match ambil(tanggal, kode_dpd).await {
            Ok(urutan) => Ok(urutan),
            Err(galat) if db::is_check_violation(&galat) => Err(GagalAmbilUrutan::Habis),
            Err(galat) => Err(GalatPenyimpanan::dari(galat).into()),
        }
    }
}

/// Satu pernyataan atomik: baris tanggal dan DPD itu dikunci sampai transaksi pendaftaran selesai,
/// jadi pendaftaran bersamaan menunggu dan mendapat urutan berikutnya. Dalam savepoint, agar urutan
/// yang habis (CHECK) tidak membatalkan transaksi pemanggil.
async fn ambil(tanggal: &TanggalDaftar, kode_dpd: &KodeWilayah) -> laravel::Result<u16> {
    let tanggal = ke_date(tanggal)?;
    let kode = kode_dpd.nilai();
    let urutan: Option<i32> = db::transaction(async |_| {
        db::query!(
            "INSERT INTO urutan_nomor_santri (tanggal, kode_dpd, terakhir)
             VALUES ({tanggal}, {kode}, 1)
             ON CONFLICT (tanggal, kode_dpd)
             DO UPDATE SET terakhir = urutan_nomor_santri.terakhir + 1
             RETURNING terakhir"
        )
        .scalar()
        .await
    })
    .await?;
    let urutan = urutan.ok_or_else(|| laravel::Error::msg("urutan nomor santri tidak kembali"))?;
    Ok(u16::try_from(urutan)?)
}

fn ke_date(tanggal: &TanggalDaftar) -> laravel::Result<Date> {
    let tahun = i16::try_from(tanggal.tahun())?;
    let bulan = i8::try_from(tanggal.bulan())?;
    let hari = i8::try_from(tanggal.hari())?;
    Ok(Date::new(tahun, bulan, hari)?)
}
