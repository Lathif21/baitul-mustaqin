//! Adaptor izin: PostgreSQL untuk izin, dan kedatangan sementara sampai Langkah 5.

mod beranda;
mod daftar_izin;
mod santri_izin;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::izin::domain::{
    FilterIzin, HalamanIzin, IzinBaru, IzinTersimpan, KeadaanKedatangan, Pembaca, Pembatalan,
    PortKedatangan, RepositoriIzin, SantriIzin, StatusTersimpan,
};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

pub struct RepositoriIzinDatabase;

impl RepositoriIzin for RepositoriIzinDatabase {
    async fn santri(
        &self,
        santri_id: &str,
        pembaca: &Pembaca<'_>,
    ) -> Result<Option<SantriIzin>, GalatPenyimpanan> {
        let cakupan = kabkota(pembaca.cakupan);
        santri_izin::santri(santri_id, cakupan, pembaca.sekarang)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn simpan(&self, izin: &IzinBaru) -> Result<String, GalatPenyimpanan> {
        simpan(izin).await.map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(
        &self,
        izin_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<IzinTersimpan>, GalatPenyimpanan> {
        temukan(izin_id, kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn batalkan(&self, pembatalan: &Pembatalan) -> Result<(), GalatPenyimpanan> {
        batalkan(pembatalan).await.map_err(GalatPenyimpanan::dari)
    }

    async fn daftar(
        &self,
        filter: &FilterIzin,
        pembaca: &Pembaca<'_>,
    ) -> Result<HalamanIzin, GalatPenyimpanan> {
        let cakupan = kabkota(pembaca.cakupan);
        daftar_izin::daftar(filter, cakupan, pembaca.sekarang)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

/// Tabel kedatangan baru dibuat di Langkah 5; sampai itu tidak ada santri yang di pondok atau
/// pernah keluar dari pondok lewat sistem.
pub struct KedatanganBelumAda;

impl PortKedatangan for KedatanganBelumAda {
    async fn keadaan(&self, _santri_id: &str) -> Result<KeadaanKedatangan, GalatPenyimpanan> {
        Ok(KeadaanKedatangan::default())
    }
}

fn kabkota(cakupan: &CakupanWilayah) -> Option<&str> {
    cakupan.kode_kabkota().map(|kode| kode.nilai())
}

async fn simpan(izin: &IzinBaru) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    let terbit = ke_timestamp(izin.diterbitkan_at)?;
    let kedaluwarsa = ke_timestamp(izin.kedaluwarsa_at)?;
    let oleh = izin.diterbitkan_oleh.as_deref();
    db::query!(
        "INSERT INTO izin (id, santri_id, dpd_id, diterbitkan_oleh, diterbitkan_at, kedaluwarsa_at,
                           status, created_at, updated_at)
         VALUES ({id}::uuid, {izin.santri_id}::uuid, {izin.dpd_id}::uuid, {oleh}::uuid, {terbit},
                 {kedaluwarsa}, 'aktif', {terbit}, {terbit})"
    )
    .insert()
    .await?;
    Ok(id)
}

/// Dikunci sampai transaksi pembatalan selesai; cakupan lewat kab/kota DPD izin itu.
async fn temukan(izin_id: &str, kabkota: Option<&str>) -> laravel::Result<Option<IzinTersimpan>> {
    let baris = db::query!(
        "SELECT i.id::text AS id, i.santri_id::text AS santri_id, i.status, i.kedaluwarsa_at
         FROM izin i
         JOIN dpd dp ON dp.id = i.dpd_id
         WHERE i.id = {izin_id}::uuid
           AND ({kabkota}::text IS NULL OR dp.kode_kabkota = {kabkota})
         FOR UPDATE OF i"
    )
    .select_one()
    .await?;
    baris.as_ref().map(baca_tersimpan).transpose()
}

fn baca_tersimpan(baris: &AnyRow) -> laravel::Result<IzinTersimpan> {
    let status: String = baris.try_get("status")?;
    let kedaluwarsa: Timestamp = baris.try_get("kedaluwarsa_at")?;
    Ok(IzinTersimpan {
        id: baris.try_get("id")?,
        santri_id: baris.try_get("santri_id")?,
        status: baca_status(&status)?,
        kedaluwarsa_at: ke_waktu_sistem(kedaluwarsa),
    })
}

pub(super) fn baca_status(kode: &str) -> laravel::Result<StatusTersimpan> {
    StatusTersimpan::dari_kode(kode).ok_or_else(|| laravel::Error::msg("status izin tidak dikenal"))
}

async fn batalkan(pembatalan: &Pembatalan) -> laravel::Result<()> {
    let waktu = ke_timestamp(pembatalan.waktu)?;
    let oleh = pembatalan.oleh.as_deref();
    db::query!(
        "UPDATE izin SET status = 'dibatalkan', dibatalkan_oleh = {oleh}::uuid,
                dibatalkan_at = {waktu}, updated_at = {waktu}
         WHERE id = {pembatalan.izin_id}::uuid AND status = 'aktif'"
    )
    .update()
    .await?;
    Ok(())
}
