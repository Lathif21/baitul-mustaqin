use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{Nik, PemilikNik, RepositoriPemilikNik};

/// Mencari santri pemilik NIK di tabel santri, dengan kab/kota domisili terkininya (NIK-02).
pub struct RepositoriPemilikNikDatabase;

impl RepositoriPemilikNik for RepositoriPemilikNikDatabase {
    async fn cari(&self, nik: &Nik) -> Result<Option<PemilikNik>, GalatPenyimpanan> {
        let nik = nik.nilai();
        let baris = db::query!(
            "SELECT s.id::text AS id, d.kode_kabkota FROM santri s
             JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
             WHERE s.nik = {nik} AND s.deleted_at IS NULL"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris.as_ref().map(baca_pemilik).transpose()
    }
}

fn baca_pemilik(baris: &AnyRow) -> Result<PemilikNik, GalatPenyimpanan> {
    let kode: String = baris
        .try_get("kode_kabkota")
        .map_err(GalatPenyimpanan::dari)?;
    Ok(PemilikNik {
        santri_id: baris.try_get("id").map_err(GalatPenyimpanan::dari)?,
        kode_kabkota: KodeWilayah::dari(&kode).map_err(GalatPenyimpanan::dari)?,
    })
}
