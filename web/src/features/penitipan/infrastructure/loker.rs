//! Loker di PostgreSQL. Kode unik dijaga `loker_kode_unique`, awalan sesuai jenis kelamin dijaga
//! `loker_kode_sesuai_jenis`.

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::penitipan::domain::{
    GagalTambahLoker, LokerBaru, RepositoriLoker, RingkasanLoker,
};
use crate::features::santri::domain::JenisKelamin;

pub struct RepositoriLokerDatabase;

impl RepositoriLoker for RepositoriLokerDatabase {
    /// Jumlah penitipan aktif masih 0: tabel penitipan dibuat bersama API pos (TTP-05).
    async fn daftar(&self) -> Result<Vec<RingkasanLoker>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT id::text AS id, kode, jenis_kelamin FROM loker
             ORDER BY jenis_kelamin, substring(kode from 4)::int"
        )
        .select()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        let loker = baris.iter().map(baca_loker).collect::<laravel::Result<_>>();
        loker.map_err(GalatPenyimpanan::dari)
    }

    async fn nomor_terakhir(&self, jenis_kelamin: JenisKelamin) -> Result<u32, GalatPenyimpanan> {
        let jenis = jenis_kelamin.kode();
        let nomor: Option<i32> = db::query!(
            "SELECT coalesce(max(substring(kode from 4)::int), 0) FROM loker
             WHERE jenis_kelamin = {jenis}"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        let nomor = u32::try_from(nomor.unwrap_or_default());
        nomor.map_err(|galat| GalatPenyimpanan::dari(laravel::Error::msg(galat.to_string())))
    }

    async fn tambah(&self, loker: &LokerBaru) -> Result<String, GagalTambahLoker> {
        let hasil = db::transaction(async |_| sisipkan(loker).await).await;
        hasil.map_err(|galat| {
            if db::is_unique_violation(&galat) {
                return GagalTambahLoker::KodeSudahAda;
            }
            GagalTambahLoker::Penyimpanan(GalatPenyimpanan::dari(galat))
        })
    }
}

async fn sisipkan(loker: &LokerBaru) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    let (kode, jenis) = (&loker.kode, loker.jenis_kelamin.kode());
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO loker (id, kode, jenis_kelamin, created_at, updated_at)
         VALUES ({id}::uuid, {kode}, {jenis}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(id)
}

fn baca_loker(baris: &AnyRow) -> laravel::Result<RingkasanLoker> {
    let kode: String = baris.try_get("jenis_kelamin")?;
    let jenis_kelamin = JenisKelamin::dari_kode(&kode)
        .ok_or_else(|| laravel::Error::msg("jenis kelamin loker tidak dikenal"))?;
    Ok(RingkasanLoker {
        id: baris.try_get("id")?,
        kode: baris.try_get("kode")?,
        jenis_kelamin,
        penitipan_aktif: 0,
    })
}
