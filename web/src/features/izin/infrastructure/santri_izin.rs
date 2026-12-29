//! Santri yang diminta izinnya, dalam cakupan lewat domisili terkini (D-55), beserta DPD
//! kab/kota domisilinya dan izin aktifnya.

use std::time::SystemTime;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::features::izin::domain::{IzinAktif, SantriIzin};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

/// Baris santri dikunci sampai transaksi selesai, agar dua penerbitan bersamaan berurutan dan
/// pemeriksaan izin aktif di dalamnya tetap benar.
pub(super) async fn santri(
    santri_id: &str,
    kabkota: Option<&str>,
    sekarang: SystemTime,
) -> laravel::Result<Option<SantriIzin>> {
    let Some(baris) = baris_santri(santri_id, kabkota).await? else {
        return Ok(None);
    };
    let mut santri = baca_santri(&baris)?;
    santri.izin_aktif = izin_aktif(santri_id, sekarang).await?;
    Ok(Some(santri))
}

async fn baris_santri(santri_id: &str, kabkota: Option<&str>) -> laravel::Result<Option<AnyRow>> {
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, k.nama AS nama_kabkota,
                s.status_nik IN ('valid_lokal', 'terverifikasi_dukcapil') AS nik_valid,
                dp.id::text AS dpd_id
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         LEFT JOIN dpd dp ON dp.kode_kabkota = d.kode_kabkota
         WHERE s.id = {santri_id}::uuid AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
         FOR UPDATE OF s"
    )
    .select_one()
    .await
}

fn baca_santri(baris: &AnyRow) -> laravel::Result<SantriIzin> {
    Ok(SantriIzin {
        id: baris.try_get("id")?,
        nomor: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        nama_kabkota: baris.try_get("nama_kabkota")?,
        is_nik_valid: baris.try_get("nik_valid")?,
        dpd_id: baris.try_get("dpd_id")?,
        izin_aktif: None,
    })
}

async fn izin_aktif(santri_id: &str, sekarang: SystemTime) -> laravel::Result<Option<IzinAktif>> {
    let sekarang = ke_timestamp(sekarang)?;
    let baris = db::query!(
        "SELECT id::text AS id, diterbitkan_at, kedaluwarsa_at FROM izin
         WHERE santri_id = {santri_id}::uuid AND status = 'aktif' AND kedaluwarsa_at > {sekarang}
         ORDER BY diterbitkan_at DESC LIMIT 1"
    )
    .select_one()
    .await?;
    baris.as_ref().map(baca_izin_aktif).transpose()
}

fn baca_izin_aktif(baris: &AnyRow) -> laravel::Result<IzinAktif> {
    let terbit: Timestamp = baris.try_get("diterbitkan_at")?;
    let kedaluwarsa: Timestamp = baris.try_get("kedaluwarsa_at")?;
    Ok(IzinAktif {
        id: baris.try_get("id")?,
        diterbitkan_at: ke_waktu_sistem(terbit),
        kedaluwarsa_at: ke_waktu_sistem(kedaluwarsa),
    })
}
