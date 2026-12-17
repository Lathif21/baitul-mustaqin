//! Jumlah izin aktif di beranda (D-68): izin dibaca lewat kab/kota DPD tempat izin dicatat
//! (D-55), santri yang dihapus lunak tidak dihitung.

use laravel::db;

use crate::bersama::GalatPenyimpanan;
use crate::features::izin::domain::{Pembaca, RepositoriBerandaIzin};
use crate::waktu::ke_timestamp;

use super::{RepositoriIzinDatabase, kabkota};

impl RepositoriBerandaIzin for RepositoriIzinDatabase {
    async fn jumlah_aktif(&self, pembaca: &Pembaca<'_>) -> Result<u64, GalatPenyimpanan> {
        jumlah_aktif(kabkota(pembaca.cakupan), pembaca)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn jumlah_aktif(kabkota: Option<&str>, pembaca: &Pembaca<'_>) -> laravel::Result<u64> {
    let sekarang = ke_timestamp(pembaca.sekarang)?;
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM izin i
         JOIN santri s ON s.id = i.santri_id AND s.deleted_at IS NULL
         JOIN dpd dp ON dp.id = i.dpd_id
         WHERE i.status = 'aktif' AND i.kedaluwarsa_at > {sekarang}
           AND ({kabkota}::text IS NULL OR dp.kode_kabkota = {kabkota})"
    )
    .scalar()
    .await?;
    Ok(u64::try_from(jumlah.unwrap_or_default())?)
}
