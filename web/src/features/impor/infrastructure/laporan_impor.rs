//! Bacaan halaman impor: ringkasan batch dan baris gagal (IMP-01).

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::impor::domain::{BarisGagal, LaporanImpor, RingkasanBatch};
use crate::waktu::ke_waktu_sistem;

use super::repositori_impor::{RepositoriImporDatabase, baca_status};

/// Batch terbaru yang tampil di halaman impor.
const BATAS_DAFTAR_BATCH: i64 = 50;

impl LaporanImpor for RepositoriImporDatabase {
    async fn ringkasan(&self, id: &str) -> Result<Option<RingkasanBatch>, GalatPenyimpanan> {
        ringkasan(Some(id), 1)
            .await
            .map(|semua| semua.into_iter().next())
            .map_err(GalatPenyimpanan::dari)
    }

    async fn daftar(&self) -> Result<Vec<RingkasanBatch>, GalatPenyimpanan> {
        ringkasan(None, BATAS_DAFTAR_BATCH)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn baris_gagal(&self, id: &str, batas: u32) -> Result<Vec<BarisGagal>, GalatPenyimpanan> {
        baris_gagal(id, batas).await.map_err(GalatPenyimpanan::dari)
    }
}

/// Satu batch (`id`) atau batch terbaru, dengan hitungan baris per status.
async fn ringkasan(id: Option<&str>, batas: i64) -> laravel::Result<Vec<RingkasanBatch>> {
    let baris = db::query!(
        "SELECT b.id::text AS id, b.nama_file, b.status, b.created_at, b.jumlah_baris,
                b.baris_dibaca, b.alasan_gagal, b.file_path IS NOT NULL AS sedang_dibaca,
                count(r.id) FILTER (WHERE r.status = 'terbaca') AS terbaca,
                count(r.id) FILTER (WHERE r.status = 'gagal') AS gagal
         FROM impor_batch b
         LEFT JOIN impor_baris r ON r.batch_id = b.id
         WHERE ({id}::text IS NULL OR b.id = {id}::uuid)
         GROUP BY b.id
         ORDER BY b.created_at DESC, b.id DESC
         LIMIT {batas}"
    )
    .select()
    .await?;
    baris.iter().map(baca_ringkasan).collect()
}

fn baca_ringkasan(baris: &AnyRow) -> laravel::Result<RingkasanBatch> {
    let dibuat: Timestamp = baris.try_get("created_at")?;
    let jumlah_baris: Option<i32> = baris.try_get("jumlah_baris")?;
    let dibaca: i32 = baris.try_get("baris_dibaca")?;
    let terbaca: i64 = baris.try_get("terbaca")?;
    let gagal: i64 = baris.try_get("gagal")?;
    Ok(RingkasanBatch {
        id: baris.try_get("id")?,
        nama_file: baris.try_get("nama_file")?,
        status: baca_status(baris)?,
        sedang_dibaca: baris.try_get("sedang_dibaca")?,
        dibuat: ke_waktu_sistem(dibuat),
        jumlah_baris: jumlah_baris.map(u32::try_from).transpose()?,
        baris_dibaca: u32::try_from(dibaca)?,
        terbaca: u32::try_from(terbaca)?,
        gagal: u32::try_from(gagal)?,
        alasan_gagal: baris.try_get("alasan_gagal")?,
    })
}

async fn baris_gagal(id: &str, batas: u32) -> laravel::Result<Vec<BarisGagal>> {
    let batas = i64::from(batas);
    let baris = db::query!(
        "SELECT nomor_baris, pesan FROM impor_baris
         WHERE batch_id = {id}::uuid AND status = 'gagal'
         ORDER BY nomor_baris LIMIT {batas}"
    )
    .select()
    .await?;
    baris
        .iter()
        .map(|baris| {
            let nomor: i32 = baris.try_get("nomor_baris")?;
            Ok(BarisGagal {
                nomor_baris: u32::try_from(nomor)?,
                alasan: baris.try_get("pesan")?,
            })
        })
        .collect()
}
