//! Bacaan halaman impor: ringkasan batch dan baris gagal (IMP-01 s.d. IMP-03).

use std::collections::HashMap;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::impor::domain::{
    BarisGagal, BarisPerluCek, HitunganBaris, LaporanImpor, RingkasanBatch,
};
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

    async fn baris_perlu_cek(
        &self,
        id: &str,
        batas: u32,
    ) -> Result<Vec<BarisPerluCek>, GalatPenyimpanan> {
        baris_perlu_cek(id, batas)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

/// Satu batch (`id`) atau batch terbaru, dengan hitungan barisnya.
async fn ringkasan(id: Option<&str>, batas: i64) -> laravel::Result<Vec<RingkasanBatch>> {
    let baris = db::query!(
        "SELECT id::text AS id, nama_file, status, created_at, jumlah_baris, baris_dibaca,
                alasan_gagal, file_path IS NOT NULL AS sedang_dibaca,
                (disimpan_at IS NOT NULL AND status = 'diproses') AS sedang_disimpan
         FROM impor_batch
         WHERE ({id}::text IS NULL OR id = {id}::uuid)
         ORDER BY created_at DESC, id DESC
         LIMIT {batas}"
    )
    .select()
    .await?;
    let hitungan = hitungan_baris(&baris).await?;
    baris
        .iter()
        .map(|satu| baca_ringkasan(satu, &hitungan))
        .collect()
}

/// Hitungan baris per batch dalam satu query; batch tanpa baris tidak ada di peta.
async fn hitungan_baris(batch: &[AnyRow]) -> laravel::Result<HashMap<String, HitunganBaris>> {
    let baris = pilih_hitungan(&json_id_batch(batch)?).await?;
    baris.iter().map(baca_hitungan).collect()
}

async fn pilih_hitungan(id_batch: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT r.batch_id::text AS batch_id,
                count(*) FILTER (WHERE r.status = 'terbaca') AS terbaca,
                count(*) FILTER (WHERE r.status = 'baru') AS baru,
                count(*) FILTER (WHERE r.status = 'perlu_cek') AS perlu_cek,
                count(*) FILTER (WHERE r.status = 'diperbarui') AS diperbarui,
                count(*) FILTER (WHERE r.status = 'gagal') AS gagal,
                count(*) FILTER (
                    WHERE (r.data_mentah->'normal'->>'tanggal_lahir_perlu_dilengkapi')::boolean
                ) AS perlu_dilengkapi,
                count(*) FILTER (WHERE p.id IS NOT NULL AND p.kode_kabkota IS NULL) AS belum_cocok
         FROM impor_baris r
         LEFT JOIN pencocokan_kabkota p ON p.teks_asli = r.data_mentah->'normal'->>'kabkota_kunci'
         WHERE r.batch_id::text IN (SELECT jsonb_array_elements_text({id_batch}::jsonb))
         GROUP BY r.batch_id"
    )
    .select()
    .await
}

/// ID batch sebagai larik JSON, untuk satu parameter query.
fn json_id_batch(batch: &[AnyRow]) -> laravel::Result<String> {
    let id_batch: Vec<String> = batch
        .iter()
        .map(|satu| satu.try_get("id"))
        .collect::<Result<_, _>>()?;
    Ok(serde_json::to_string(&id_batch)?)
}

fn baca_hitungan(baris: &AnyRow) -> laravel::Result<(String, HitunganBaris)> {
    let angka = |kolom: &str| -> laravel::Result<u32> {
        let nilai: i64 = baris.try_get(kolom)?;
        Ok(u32::try_from(nilai)?)
    };
    let hitungan = HitunganBaris {
        terbaca: angka("terbaca")?,
        baru: angka("baru")?,
        perlu_cek: angka("perlu_cek")?,
        diperbarui: angka("diperbarui")?,
        gagal: angka("gagal")?,
        tanggal_lahir_perlu_dilengkapi: angka("perlu_dilengkapi")?,
        kabkota_belum_cocok: angka("belum_cocok")?,
    };
    Ok((baris.try_get("batch_id")?, hitungan))
}

fn baca_ringkasan(
    baris: &AnyRow,
    hitungan: &HashMap<String, HitunganBaris>,
) -> laravel::Result<RingkasanBatch> {
    let id: String = baris.try_get("id")?;
    let dibuat: Timestamp = baris.try_get("created_at")?;
    let jumlah_baris: Option<i32> = baris.try_get("jumlah_baris")?;
    let dibaca: i32 = baris.try_get("baris_dibaca")?;
    Ok(RingkasanBatch {
        hitungan: hitungan.get(&id).cloned().unwrap_or_default(),
        id,
        nama_file: baris.try_get("nama_file")?,
        status: baca_status(baris)?,
        sedang_dibaca: baris.try_get("sedang_dibaca")?,
        sedang_disimpan: baris.try_get("sedang_disimpan")?,
        dibuat: ke_waktu_sistem(dibuat),
        jumlah_baris: jumlah_baris.map(u32::try_from).transpose()?,
        baris_dibaca: u32::try_from(dibaca)?,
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

async fn baris_perlu_cek(id: &str, batas: u32) -> laravel::Result<Vec<BarisPerluCek>> {
    let batas = i64::from(batas);
    let baris = db::query!(
        "SELECT nomor_baris, pesan, santri_id::text AS santri_id FROM impor_baris
         WHERE batch_id = {id}::uuid AND status = 'perlu_cek'
         ORDER BY nomor_baris LIMIT {batas}"
    )
    .select()
    .await?;
    baris.iter().map(baca_perlu_cek).collect()
}

fn baca_perlu_cek(baris: &AnyRow) -> laravel::Result<BarisPerluCek> {
    let nomor: i32 = baris.try_get("nomor_baris")?;
    let pesan: Option<String> = baris.try_get("pesan")?;
    Ok(BarisPerluCek {
        nomor_baris: u32::try_from(nomor)?,
        alasan: pesan
            .iter()
            .flat_map(|pesan| pesan.split(','))
            .map(str::to_owned)
            .collect(),
        santri_id: baris.try_get("santri_id")?,
    })
}
