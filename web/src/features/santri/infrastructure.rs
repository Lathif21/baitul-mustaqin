mod calon_duplikat;
mod foto;
mod gabung_santri;
mod hapus_santri;
mod kedatangan_sebelumnya;
mod kunci_dihapus;
mod lengkapi_nik;
mod pencarian_santri;
mod profil_santri;
mod repositori_domisili;
mod repositori_santri;
mod repositori_santri_lama;
mod ringkasan_beranda;
mod santri_lama_sama;
mod ubah_santri;

use laravel::db;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::wilayah::domain::KodeWilayah;
use crate::waktu::ke_date;

pub use calon_duplikat::RepositoriCalonDuplikatDatabase;
pub use foto::PenyimpanFotoDisk;
pub use hapus_santri::RepositoriHapusSantriDatabase;
pub use kedatangan_sebelumnya::RepositoriKedatanganSebelumnyaDatabase;
pub use kunci_dihapus::RepositoriKunciDihapusDatabase;
pub use lengkapi_nik::RepositoriLengkapiNikDatabase;
pub use repositori_domisili::RepositoriDomisiliDatabase;
pub use repositori_santri::RepositoriSantriDatabase;
pub use repositori_santri_lama::RepositoriSantriLamaDatabase;
pub use ringkasan_beranda::RepositoriRingkasanBerandaDatabase;
pub use ubah_santri::RepositoriUbahSantriDatabase;

use super::domain::{GagalAmbilUrutan, RepositoriUrutanNomor};

pub struct RepositoriUrutanNomorDatabase;

impl RepositoriUrutanNomor for RepositoriUrutanNomorDatabase {
    async fn ambil_berikutnya(
        &self,
        tanggal: &Tanggal,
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
async fn ambil(tanggal: &Tanggal, kode_dpd: &KodeWilayah) -> laravel::Result<u16> {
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
