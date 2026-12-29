//! Adaptor jumlah kedatangan sebelumnya (SAN-06).

use laravel::db;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::RepositoriKedatanganSebelumnya;

pub struct RepositoriKedatanganSebelumnyaDatabase;

impl RepositoriKedatanganSebelumnya for RepositoriKedatanganSebelumnyaDatabase {
    async fn simpan(&self, santri_id: &str, jumlah: Option<u32>) -> Result<bool, GalatPenyimpanan> {
        simpan(santri_id, jumlah)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn simpan(santri_id: &str, jumlah: Option<u32>) -> laravel::Result<bool> {
    let jumlah = jumlah.map(i32::try_from).transpose()?;
    let diubah = db::query!(
        "UPDATE santri
         SET jumlah_kedatangan_sebelumnya = {jumlah}, perlu_cek_kedatangan = false,
             updated_at = now()
         WHERE id = {santri_id}::uuid AND deleted_at IS NULL"
    )
    .update()
    .await?;
    Ok(diubah > 0)
}
