//! Daftar izin (IZN-03): izin dalam cakupan lewat kab/kota DPD tempat izin dicatat (D-55),
//! terbaru lebih dulu. Status aktif dan kedaluwarsa dibedakan dengan `kedaluwarsa_at`.

use std::time::SystemTime;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::features::izin::domain::{
    BarisIzin, FilterIzin, HalamanIzin, StatusIzin, UKURAN_HALAMAN_IZIN,
};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

use super::baca_status;

pub(super) async fn daftar(
    filter: &FilterIzin,
    kabkota: Option<&str>,
    sekarang: SystemTime,
) -> laravel::Result<HalamanIzin> {
    let baris = baris_daftar(filter, kabkota, ke_timestamp(sekarang)?).await?;
    let mut izin = baris
        .iter()
        .map(|satu| baca_baris(satu, sekarang))
        .collect::<laravel::Result<Vec<_>>>()?;
    let ukuran = usize::try_from(UKURAN_HALAMAN_IZIN)?;
    let ada_berikutnya = izin.len() > ukuran;
    izin.truncate(ukuran);
    Ok(HalamanIzin {
        izin,
        ada_berikutnya,
    })
}

async fn baris_daftar(
    filter: &FilterIzin,
    kabkota: Option<&str>,
    sekarang: Timestamp,
) -> laravel::Result<Vec<AnyRow>> {
    let (status, (batas, lewati)) = (filter.status.map(StatusIzin::kode), potongan(filter));
    db::query!(
        "SELECT i.id::text AS id, i.santri_id::text AS santri_id, s.nomor_santri, s.nama,
                k.nama AS nama_kabkota, i.diterbitkan_at, i.kedaluwarsa_at, i.status,
                p.username AS penerbit
         FROM izin i
         JOIN santri s ON s.id = i.santri_id
         JOIN dpd dp ON dp.id = i.dpd_id
         JOIN wilayah k ON k.kode = dp.kode_kabkota
         LEFT JOIN pengguna p ON p.id = i.diterbitkan_oleh
         WHERE ({kabkota}::text IS NULL OR dp.kode_kabkota = {kabkota})
           AND ({status}::text IS NULL OR {status} = CASE
                WHEN i.status = 'aktif' AND i.kedaluwarsa_at <= {sekarang} THEN 'kedaluwarsa'
                ELSE i.status END)
         ORDER BY i.diterbitkan_at DESC, i.id DESC LIMIT {batas} OFFSET {lewati}"
    )
    .select()
    .await
}

/// LIMIT dan OFFSET: satu baris lebih untuk tahu apakah ada halaman berikutnya.
fn potongan(filter: &FilterIzin) -> (i64, i64) {
    let ukuran = i64::from(UKURAN_HALAMAN_IZIN);
    (ukuran + 1, i64::from(filter.halaman.max(1) - 1) * ukuran)
}

fn baca_baris(baris: &AnyRow, sekarang: SystemTime) -> laravel::Result<BarisIzin> {
    let status: String = baris.try_get("status")?;
    let terbit: Timestamp = baris.try_get("diterbitkan_at")?;
    let kedaluwarsa = ke_waktu_sistem(baris.try_get::<Timestamp>("kedaluwarsa_at")?);
    Ok(BarisIzin {
        id: baris.try_get("id")?,
        santri_id: baris.try_get("santri_id")?,
        nomor_santri: baris.try_get("nomor_santri")?,
        nama_santri: baris.try_get("nama")?,
        nama_kabkota: baris.try_get("nama_kabkota")?,
        diterbitkan_at: ke_waktu_sistem(terbit),
        kedaluwarsa_at: kedaluwarsa,
        status: StatusIzin::pada(baca_status(&status)?, kedaluwarsa, sekarang),
        penerbit: baris.try_get("penerbit")?,
    })
}
