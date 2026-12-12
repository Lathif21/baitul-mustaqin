//! Penyimpanan baris terbaca menjadi santri (IMP-04 s.d. IMP-06, D-70): tanda mulai, baris siap
//! dengan kab/kota hasil pencocokan, hasil per baris, dan ringkasan akhir batch.

use laravel::db::{self, AnyRow};
use serde_json::Value;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::impor::domain::{
    BarisDisimpan, BarisSiap, HasilSimpan, RepositoriSimpanImpor,
};
use crate::features::wilayah::domain::KodeWilayah;

use super::RepositoriImporDatabase;
use super::data_mentah::baca_normal;

impl RepositoriSimpanImpor for RepositoriImporDatabase {
    async fn mulai_simpan(&self, batch_id: &str) -> Result<bool, GalatPenyimpanan> {
        let jumlah = db::query!(
            "UPDATE impor_batch SET disimpan_at = now(), updated_at = now()
             WHERE id = {batch_id}::uuid AND disimpan_at IS NULL"
        )
        .update()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        Ok(jumlah == 1)
    }

    async fn baris_siap(&self, batch_id: &str) -> Result<Vec<BarisSiap>, GalatPenyimpanan> {
        baris_siap(batch_id).await.map_err(GalatPenyimpanan::dari)
    }

    async fn catat_baris(&self, baris: &BarisDisimpan) -> Result<(), GalatPenyimpanan> {
        catat_baris(baris).await.map_err(GalatPenyimpanan::dari)
    }

    async fn selesai_simpan(&self, batch_id: &str) -> Result<(), GalatPenyimpanan> {
        selesai_simpan(batch_id)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn baris_siap(batch_id: &str) -> laravel::Result<Vec<BarisSiap>> {
    let baris = db::query!(
        "SELECT r.id::text AS id, r.data_mentah, p.kode_kabkota
         FROM impor_baris r
         LEFT JOIN pencocokan_kabkota p
             ON p.teks_asli = r.data_mentah->'normal'->>'kabkota_kunci'
         WHERE r.batch_id = {batch_id}::uuid AND r.status = 'terbaca'
         ORDER BY r.nomor_baris"
    )
    .select()
    .await?;
    baris.iter().map(baca_siap).collect()
}

fn baca_siap(baris: &AnyRow) -> laravel::Result<BarisSiap> {
    let kode: Option<String> = baris.try_get("kode_kabkota")?;
    let data_mentah: Value = baris.try_get("data_mentah")?;
    Ok(BarisSiap {
        id: baris.try_get("id")?,
        normal: baca_normal(data_mentah)?,
        kode_kabkota: kode.as_deref().map(KodeWilayah::dari).transpose()?,
    })
}

async fn catat_baris(baris: &BarisDisimpan) -> laravel::Result<()> {
    let (status, pesan, santri_id) = match &baris.hasil {
        HasilSimpan::Baru { santri_id } => ("baru", None, Some(santri_id.as_str())),
        HasilSimpan::Diperbarui { santri_id } => ("diperbarui", None, Some(santri_id.as_str())),
        HasilSimpan::PerluCek { santri_id, alasan } => {
            let kode: Vec<_> = alasan.iter().map(KodeKesalahan::kode).collect();
            ("perlu_cek", Some(kode.join(",")), Some(santri_id.as_str()))
        }
        HasilSimpan::Gagal(alasan) => ("gagal", Some(alasan.kode().to_owned()), None),
    };
    let id = baris.baris_id.as_str();
    db::query!(
        "UPDATE impor_baris SET status = {status}, pesan = {pesan},
                santri_id = {santri_id}::uuid, updated_at = now()
         WHERE id = {id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}

/// Batch dengan baris gagal atau perlu cek menunggu ditinjau Admin; lainnya selesai (D-70).
/// Data mentah semua baris dihapus bersama ringkasan (PRIV-05, D-71).
async fn selesai_simpan(batch_id: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        ringkas_batch(batch_id).await?;
        hapus_data_mentah(batch_id).await
    })
    .await
}

async fn hapus_data_mentah(batch_id: &str) -> laravel::Result<()> {
    db::query!(
        "UPDATE impor_baris SET data_mentah = NULL, updated_at = now()
         WHERE batch_id = {batch_id}::uuid AND data_mentah IS NOT NULL"
    )
    .update()
    .await
    .map(drop)
}

async fn ringkas_batch(batch_id: &str) -> laravel::Result<()> {
    db::query!(
        "UPDATE impor_batch b
         SET jumlah_baru = c.baru, jumlah_diperbarui = c.diperbarui, jumlah_gagal = c.gagal,
             jumlah_perlu_cek = c.perlu_cek,
             status = CASE WHEN c.gagal + c.perlu_cek > 0 THEN 'perlu_tinjau' ELSE 'selesai' END,
             updated_at = now()
         FROM (SELECT count(*) FILTER (WHERE status = 'baru') AS baru,
                      count(*) FILTER (WHERE status = 'diperbarui') AS diperbarui,
                      count(*) FILTER (WHERE status = 'gagal') AS gagal,
                      count(*) FILTER (WHERE status = 'perlu_cek') AS perlu_cek
               FROM impor_baris WHERE batch_id = {batch_id}::uuid) c
         WHERE b.id = {batch_id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}
