//! Kedatangan santri untuk penerbitan izin (IZN-01, D-73), dibaca dari tabel kedatangan.

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::izin::domain::{KeadaanKedatangan, PortKedatangan};
use crate::waktu::ke_waktu_sistem;

pub struct KedatanganDatabase;

impl PortKedatangan for KedatanganDatabase {
    async fn keadaan(&self, santri_id: &str) -> Result<KeadaanKedatangan, GalatPenyimpanan> {
        let baris = pilih_keadaan(santri_id).await;
        baris
            .and_then(|baris| baca_keadaan(&baris))
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn pilih_keadaan(santri_id: &str) -> laravel::Result<AnyRow> {
    db::query!(
        "SELECT EXISTS (SELECT 1 FROM kedatangan
                        WHERE santri_id = {santri_id}::uuid AND waktu_keluar IS NULL)
                    AS is_di_pondok,
                (SELECT max(waktu_keluar) FROM kedatangan
                 WHERE santri_id = {santri_id}::uuid) AS keluar_terakhir"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::Error::msg("keadaan kedatangan tidak terbaca"))
}

fn baca_keadaan(baris: &AnyRow) -> laravel::Result<KeadaanKedatangan> {
    let keluar: Option<Timestamp> = baris.try_get("keluar_terakhir")?;
    Ok(KeadaanKedatangan {
        is_di_pondok: baris.try_get("is_di_pondok")?,
        keluar_terakhir: keluar.map(ke_waktu_sistem),
    })
}
