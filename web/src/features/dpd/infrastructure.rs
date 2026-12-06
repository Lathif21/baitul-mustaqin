use laravel::db;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{Dpd, GagalSimpanDpd, RepositoriDpd};

pub struct RepositoriDpdDatabase;

impl RepositoriDpd for RepositoriDpdDatabase {
    async fn temukan(&self, id: &str) -> Result<Option<Dpd>, GalatPenyimpanan> {
        let baris = db::query!("SELECT kode_kabkota, nama FROM dpd WHERE id = {id}::uuid")
            .select_one()
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let Some(baris) = baris else {
            return Ok(None);
        };
        let kode: String = baris
            .try_get("kode_kabkota")
            .map_err(GalatPenyimpanan::dari)?;
        Ok(Some(Dpd {
            id: id.to_owned(),
            kode_kabkota: KodeWilayah::dari(&kode).map_err(GalatPenyimpanan::dari)?,
            nama: baris.try_get("nama").map_err(GalatPenyimpanan::dari)?,
        }))
    }

    async fn temukan_untuk(
        &self,
        kode_kabkota: &KodeWilayah,
    ) -> Result<Option<Dpd>, GalatPenyimpanan> {
        let kode = kode_kabkota.nilai();
        let baris = db::query!("SELECT id::text AS id, nama FROM dpd WHERE kode_kabkota = {kode}")
            .select_one()
            .await
            .map_err(GalatPenyimpanan::dari)?;
        baris
            .map(|baris| -> Result<Dpd, GalatPenyimpanan> {
                Ok(Dpd {
                    id: baris.try_get("id").map_err(GalatPenyimpanan::dari)?,
                    kode_kabkota: kode_kabkota.clone(),
                    nama: baris.try_get("nama").map_err(GalatPenyimpanan::dari)?,
                })
            })
            .transpose()
    }

    async fn buat(&self, kode_kabkota: &KodeWilayah, nama: &str) -> Result<Dpd, GagalSimpanDpd> {
        let dpd = Dpd {
            id: laravel::str::uuid7().to_string(),
            kode_kabkota: kode_kabkota.clone(),
            nama: nama.to_owned(),
        };
        match sisipkan(&dpd).await {
            Ok(()) => Ok(dpd),
            Err(galat) if db::is_unique_violation(&galat) => Err(GagalSimpanDpd::SudahAda),
            Err(galat) => Err(GalatPenyimpanan::dari(galat).into()),
        }
    }
}

/// Dalam savepoint, agar pelanggaran unik tidak membatalkan transaksi pemanggil.
async fn sisipkan(dpd: &Dpd) -> laravel::Result<()> {
    let (id, kode, nama) = (&dpd.id, dpd.kode_kabkota.nilai(), &dpd.nama);
    let waktu = laravel::now().timestamp();
    db::transaction(async |_| {
        db::query!(
            "INSERT INTO dpd (id, kode_kabkota, nama, created_at, updated_at)
             VALUES ({id}::uuid, {kode}, {nama}, {waktu}, {waktu})"
        )
        .insert()
        .await
    })
    .await?;
    Ok(())
}
