//! Tabel `pencocokan_kabkota` (IMP-03, D-69). Kunci teks baris impor ada di
//! `impor_baris.data_mentah -> 'normal' ->> 'kabkota_kunci'`.

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::impor::domain::{
    KabkotaTerpilih, KeputusanAdmin, Pencocokan, RepositoriPencocokan,
};
use crate::features::wilayah::domain::KodeWilayah;

pub struct RepositoriPencocokanDatabase;

impl RepositoriPencocokan for RepositoriPencocokanDatabase {
    async fn kunci_tanpa_keputusan(&self, batch_id: &str) -> Result<Vec<String>, GalatPenyimpanan> {
        kunci_tanpa_keputusan(batch_id)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn simpan_otomatis(
        &self,
        kunci: &str,
        kode: Option<&KodeWilayah>,
    ) -> Result<(), GalatPenyimpanan> {
        let id = laravel::str::uuid7().to_string();
        let kode = kode.map(KodeWilayah::nilai);
        let hasil = db::query!(
            "INSERT INTO pencocokan_kabkota (id, teks_asli, kode_kabkota, created_at, updated_at)
             VALUES ({id}::uuid, {kunci}, {kode}, now(), now())
             ON CONFLICT (teks_asli) DO NOTHING"
        )
        .insert()
        .await;
        hasil.map(drop).map_err(GalatPenyimpanan::dari)
    }

    async fn daftar(&self) -> Result<Vec<Pencocokan>, GalatPenyimpanan> {
        pilih(None).await.map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(&self, id: &str) -> Result<Option<Pencocokan>, GalatPenyimpanan> {
        let semua = pilih(Some(id)).await.map_err(GalatPenyimpanan::dari)?;
        Ok(semua.into_iter().next())
    }

    async fn putuskan(&self, keputusan: &KeputusanAdmin) -> Result<(), GalatPenyimpanan> {
        let KeputusanAdmin { id, kode, oleh } = keputusan;
        let kode = kode.nilai();
        let hasil = db::query!(
            "UPDATE pencocokan_kabkota
             SET kode_kabkota = {kode}, diputuskan_oleh = {oleh}::uuid, updated_at = now()
             WHERE id = {id}::uuid"
        )
        .update()
        .await;
        hasil.map(drop).map_err(GalatPenyimpanan::dari)
    }
}

async fn kunci_tanpa_keputusan(batch_id: &str) -> laravel::Result<Vec<String>> {
    let baris = db::query!(
        "SELECT DISTINCT r.data_mentah->'normal'->>'kabkota_kunci' AS kunci
         FROM impor_baris r
         WHERE r.batch_id = {batch_id}::uuid
           AND r.status = 'terbaca'
           AND r.data_mentah->'normal'->>'kabkota_kunci' IS NOT NULL
           AND NOT EXISTS (
               SELECT 1 FROM pencocokan_kabkota p
               WHERE p.teks_asli = r.data_mentah->'normal'->>'kabkota_kunci'
           )
         ORDER BY kunci"
    )
    .select()
    .await?;
    baris.iter().map(|satu| satu.try_get("kunci")).collect()
}

/// Satu keputusan (`id`) atau semua: antrean (belum cocok) lebih dulu, lalu urut teks. Jumlah
/// baris menghitung baris terbaca yang memakai teks itu.
async fn pilih(id: Option<&str>) -> laravel::Result<Vec<Pencocokan>> {
    let baris = db::query!(
        "SELECT p.id::text AS id, p.teks_asli, p.kode_kabkota, w.nama,
                p.diputuskan_oleh IS NULL AS otomatis,
                (SELECT count(*) FROM impor_baris r
                 WHERE r.status = 'terbaca'
                   AND r.data_mentah->'normal'->>'kabkota_kunci' = p.teks_asli) AS jumlah_baris
         FROM pencocokan_kabkota p
         LEFT JOIN wilayah w ON w.kode = p.kode_kabkota
         WHERE ({id}::text IS NULL OR p.id = {id}::uuid)
         ORDER BY p.kode_kabkota IS NOT NULL, p.teks_asli"
    )
    .select()
    .await?;
    baris.iter().map(baca_pencocokan).collect()
}

fn baca_pencocokan(baris: &AnyRow) -> laravel::Result<Pencocokan> {
    let kode: Option<String> = baris.try_get("kode_kabkota")?;
    let nama: Option<String> = baris.try_get("nama")?;
    let kabkota = match (kode, nama) {
        (Some(kode), Some(nama)) => Some(KabkotaTerpilih {
            kode: KodeWilayah::dari(&kode)?,
            nama,
        }),
        (Some(_) | None, _) => None,
    };
    let jumlah_baris: i64 = baris.try_get("jumlah_baris")?;
    Ok(Pencocokan {
        id: baris.try_get("id")?,
        teks: baris.try_get("teks_asli")?,
        kabkota,
        is_otomatis: baris.try_get("otomatis")?,
        jumlah_baris: u32::try_from(jumlah_baris)?,
    })
}
