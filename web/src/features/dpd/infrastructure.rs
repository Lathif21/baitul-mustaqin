use laravel::db;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{Dpd, GagalSimpanDpd, RepositoriDpd};

pub struct RepositoriDpdDatabase;

impl RepositoriDpd for RepositoriDpdDatabase {
    async fn ada_untuk(&self, kode_kabkota: &KodeWilayah) -> Result<bool, GalatPenyimpanan> {
        let kode = kode_kabkota.nilai();
        db::query!("SELECT EXISTS (SELECT 1 FROM dpd WHERE kode_kabkota = {kode})")
            .scalar::<bool>()
            .await
            .map(|ada| ada.unwrap_or(false))
            .map_err(GalatPenyimpanan::dari)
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
