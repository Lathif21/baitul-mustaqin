//! Tabel `impor_batch` dan `impor_baris` (IMP-01, D-64).

use laravel::db::{self, AnyRow};
use serde_json::{Value, json};

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::impor::domain::{
    BarisLama, BarisTerbaca, BatchBaru, BatchImpor, HasilBaris, RepositoriImpor, StatusBatch,
};

pub struct RepositoriImporDatabase;

impl RepositoriImpor for RepositoriImporDatabase {
    async fn buat(&self, batch: &BatchBaru) -> Result<String, GalatPenyimpanan> {
        buat(batch).await.map_err(GalatPenyimpanan::dari)
    }

    async fn batch(&self, id: &str) -> Result<Option<BatchImpor>, GalatPenyimpanan> {
        batch(id).await.map_err(GalatPenyimpanan::dari)
    }

    async fn mulai_baca(&self, id: &str, jumlah_baris: u32) -> Result<(), GalatPenyimpanan> {
        mulai_baca(id, jumlah_baris)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn simpan_baris(&self, id: &str, baris: &[BarisTerbaca]) -> Result<(), GalatPenyimpanan> {
        simpan_baris(id, baris)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn selesai_baca(&self, id: &str) -> Result<(), GalatPenyimpanan> {
        let hasil = db::query!(
            "UPDATE impor_batch SET file_path = NULL, updated_at = now() WHERE id = {id}::uuid"
        )
        .update()
        .await;
        hasil.map(drop).map_err(GalatPenyimpanan::dari)
    }

    async fn gagal(&self, id: &str, alasan: &'static str) -> Result<(), GalatPenyimpanan> {
        let hasil = db::query!(
            "UPDATE impor_batch
             SET status = 'gagal', alasan_gagal = {alasan}, file_path = NULL, updated_at = now()
             WHERE id = {id}::uuid"
        )
        .update()
        .await;
        hasil.map(drop).map_err(GalatPenyimpanan::dari)
    }
}

async fn buat(batch: &BatchBaru) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    let BatchBaru {
        nama_file,
        file_path,
        oleh,
    } = batch;
    db::query!(
        "INSERT INTO impor_batch (id, nama_file, oleh, file_path, created_at, updated_at)
         VALUES ({id}::uuid, {nama_file}, {oleh}::uuid, {file_path}, now(), now())"
    )
    .insert()
    .await?;
    Ok(id)
}

async fn batch(id: &str) -> laravel::Result<Option<BatchImpor>> {
    let baris = db::query!(
        "SELECT id::text AS id, status, file_path FROM impor_batch WHERE id = {id}::uuid"
    )
    .select_one()
    .await?;
    baris
        .map(|baris| {
            Ok(BatchImpor {
                id: baris.try_get("id")?,
                status: baca_status(&baris)?,
                file_path: baris.try_get("file_path")?,
            })
        })
        .transpose()
}

/// Baris lama batch itu dihapus agar job yang diulang tidak menggandakannya.
async fn mulai_baca(id: &str, jumlah_baris: u32) -> laravel::Result<()> {
    let jumlah = i32::try_from(jumlah_baris)?;
    db::transaction(async |_| {
        db::query!("DELETE FROM impor_baris WHERE batch_id = {id}::uuid")
            .delete()
            .await?;
        db::query!(
            "UPDATE impor_batch SET jumlah_baris = {jumlah}, baris_dibaca = 0, updated_at = now()
             WHERE id = {id}::uuid"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

/// Satu kelompok baris disisipkan dengan satu pernyataan, bersama hitungan kemajuannya.
async fn simpan_baris(id: &str, baris: &[BarisTerbaca]) -> laravel::Result<()> {
    let jumlah = i32::try_from(baris.len())?;
    let isi = Value::Array(baris.iter().map(json_baris).collect()).to_string();
    db::transaction(async |_| {
        sisipkan_baris(id, &isi).await?;
        db::query!(
            "UPDATE impor_batch SET baris_dibaca = baris_dibaca + {jumlah}, updated_at = now()
             WHERE id = {id}::uuid"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

async fn sisipkan_baris(id: &str, isi: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO impor_baris (id, batch_id, nomor_baris, data_mentah, status, pesan,
                                  created_at, updated_at)
         SELECT r.id, {id}::uuid, r.nomor_baris, r.data_mentah, r.status, r.pesan, now(), now()
         FROM jsonb_to_recordset({isi}::jsonb)
             AS r(id uuid, nomor_baris integer, data_mentah jsonb, status text, pesan text)"
    )
    .insert()
    .await?;
    Ok(())
}

fn json_baris(baris: &BarisTerbaca) -> Value {
    let (status, data_mentah, pesan) = match &baris.hasil {
        HasilBaris::Terbaca(lama) => ("terbaca", json_lama(lama), None),
        HasilBaris::Gagal(alasan) => ("gagal", Value::Null, Some(alasan.kode())),
    };
    json!({
        "id": laravel::str::uuid7().to_string(),
        "nomor_baris": baris.nomor_baris,
        "data_mentah": data_mentah,
        "status": status,
        "pesan": pesan,
    })
}

/// Isi baris apa adanya untuk normalisasi berikutnya; dihapus saat batch selesai (PRIV-05).
fn json_lama(lama: &BarisLama) -> Value {
    let tanggal_masuk = lama.tanggal_masuk.map(|tanggal| {
        format!(
            "{:04}-{:02}-{:02}",
            tanggal.tahun(),
            tanggal.bulan(),
            tanggal.hari()
        )
    });
    json!({
        "nomor_lama": lama.nomor_lama,
        "nama": lama.nama,
        "jenis_kelamin": lama.jenis_kelamin,
        "tempat_lahir": lama.tempat_lahir,
        "tanggal_lahir": lama.tanggal_lahir,
        "kabkota": lama.kabkota,
        "tanggal_masuk": tanggal_masuk,
        "jumlah_kedatangan": lama.jumlah_kedatangan,
        "jenis_identitas": lama.jenis_identitas,
        "nomor_identitas": lama.nomor_identitas,
    })
}

pub(super) fn baca_status(baris: &AnyRow) -> laravel::Result<StatusBatch> {
    let status: String = baris.try_get("status")?;
    StatusBatch::dari_kode(&status).ok_or_else(|| laravel::Error::msg("status batch tidak dikenal"))
}
