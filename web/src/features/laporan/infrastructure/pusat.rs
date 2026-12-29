//! Kedatangan Laporan Pusat (LAP-01): wilayah dari domisili saat masuk (D-13), urutan kedatangan
//! dihitung dari semua kedatangan santri itu, bukan hanya yang ada di periode.

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::RentangWaktu;
use crate::features::laporan::domain::{KedatanganPusat, RepositoriLaporanPusat};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

use super::baca::{jenis_kelamin, sebelumnya, waktu_opsional};

#[derive(Clone, Copy)]
pub struct RepositoriLaporanPusatDatabase;

impl RepositoriLaporanPusat for RepositoriLaporanPusatDatabase {
    async fn kedatangan(
        &self,
        rentang: &RentangWaktu,
    ) -> Result<Vec<KedatanganPusat>, GalatPenyimpanan> {
        kedatangan(rentang).await.map_err(GalatPenyimpanan::dari)
    }
}

async fn kedatangan(rentang: &RentangWaktu) -> laravel::Result<Vec<KedatanganPusat>> {
    let (awal, akhir) = (ke_timestamp(rentang.awal)?, ke_timestamp(rentang.akhir)?);
    let baris = db::query!(
        "SELECT CASE WHEN s.data_pribadi_dihapus_at IS NULL THEN s.nomor_santri END nomor_santri,
                s.nama, s.jenis_kelamin, s.jumlah_kedatangan_sebelumnya,
                kab.nama AS nama_kabkota, prov.nama AS nama_provinsi, k.waktu_masuk,
                k.waktu_keluar, km.nomor AS nomor_kamar, (SELECT count(*) FROM kedatangan semua
                 WHERE semua.santri_id = k.santri_id AND semua.waktu_masuk <= k.waktu_masuk)
                 AS ke_di_sistem
         FROM kedatangan k JOIN santri s ON s.id = k.santri_id
           AND (s.deleted_at IS NULL OR s.data_pribadi_dihapus_at IS NOT NULL)
         JOIN domisili d ON d.id = k.domisili_id JOIN wilayah kab ON kab.kode = d.kode_kabkota
         JOIN wilayah prov ON prov.kode = kab.kode_induk JOIN kamar km ON km.id = k.kamar_id
         WHERE k.waktu_masuk >= {awal} AND k.waktu_masuk < {akhir}
         ORDER BY k.waktu_masuk, k.id"
    )
    .select()
    .await?;
    baris.iter().map(baca_kedatangan).collect()
}

fn baca_kedatangan(baris: &AnyRow) -> laravel::Result<KedatanganPusat> {
    let ke_di_sistem: i64 = baris.try_get("ke_di_sistem")?;
    Ok(KedatanganPusat {
        nomor_santri: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        jenis_kelamin: jenis_kelamin(baris)?,
        nama_kabkota: baris.try_get("nama_kabkota")?,
        nama_provinsi: baris.try_get("nama_provinsi")?,
        waktu_masuk: ke_waktu_sistem(baris.try_get("waktu_masuk")?),
        waktu_keluar: waktu_opsional(baris, "waktu_keluar")?,
        nomor_kamar: baris.try_get("nomor_kamar")?,
        sebelumnya: sebelumnya(baris)?,
        ke_di_sistem: u32::try_from(ke_di_sistem)?,
    })
}
