//! Kedatangan aktif di beranda (KED-05, D-68). Santri yang dihapus atau di luar cakupan lewat
//! domisili terkini tidak terbaca (D-55).

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::{KedatanganDiPondok, RepositoriBerandaKedatangan};
use crate::waktu::ke_waktu_sistem;

#[derive(Clone, Copy)]
pub struct RepositoriBerandaKedatanganDatabase;

impl RepositoriBerandaKedatangan for RepositoriBerandaKedatanganDatabase {
    async fn di_pondok(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<KedatanganDiPondok>, GalatPenyimpanan> {
        di_pondok(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn jumlah_aktif(&self, cakupan: &CakupanWilayah) -> Result<u64, GalatPenyimpanan> {
        jumlah_aktif(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

fn kabkota(cakupan: &CakupanWilayah) -> Option<&str> {
    cakupan.kode_kabkota().map(|kode| kode.nilai())
}

async fn di_pondok(kabkota: Option<&str>) -> laravel::Result<Vec<KedatanganDiPondok>> {
    let baris = db::query!(
        "SELECT s.id::text AS santri_id, s.nomor_santri, s.nama, km.nomor AS nomor_kamar,
                k.waktu_masuk
         FROM kedatangan k
         JOIN santri s ON s.id = k.santri_id AND s.deleted_at IS NULL
         JOIN kamar km ON km.id = k.kamar_id
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE k.waktu_keluar IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select()
    .await?;
    baris.iter().map(baca_di_pondok).collect()
}

fn baca_di_pondok(baris: &AnyRow) -> laravel::Result<KedatanganDiPondok> {
    Ok(KedatanganDiPondok {
        santri_id: baris.try_get("santri_id")?,
        nomor_santri: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        nomor_kamar: baris.try_get("nomor_kamar")?,
        waktu_masuk: ke_waktu_sistem(baris.try_get("waktu_masuk")?),
    })
}

async fn jumlah_aktif(kabkota: Option<&str>) -> laravel::Result<u64> {
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM kedatangan k
         JOIN santri s ON s.id = k.santri_id AND s.deleted_at IS NULL
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE k.waktu_keluar IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .scalar()
    .await?;
    Ok(u64::try_from(jumlah.unwrap_or_default())?)
}
