//! Perangkat pos di PostgreSQL (AUTH-05, D-76). Token asli tidak pernah masuk query; hanya hash.

use std::time::SystemTime;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::{
    HashToken, PembuatToken, PerangkatPos, RepositoriPerangkat, RingkasanPerangkat, TokenPerangkat,
};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

/// Panjang token: 40 huruf dan angka acak dari pembangkit acak sistem operasi (± 238 bit).
const PANJANG_TOKEN: usize = 40;

pub struct PembuatTokenAcak;

impl PembuatToken for PembuatTokenAcak {
    fn buat(&self) -> TokenPerangkat {
        TokenPerangkat::dari(laravel::str::random(PANJANG_TOKEN))
    }
}

pub struct RepositoriPerangkatDatabase;

impl RepositoriPerangkat for RepositoriPerangkatDatabase {
    async fn daftarkan(&self, nama: &str, hash: &HashToken) -> Result<String, GalatPenyimpanan> {
        sisipkan(nama, hash.teks())
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn daftar(&self) -> Result<Vec<RingkasanPerangkat>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT id::text AS id, nama, terakhir_sinkron_at, token_dicabut_at
             FROM perangkat ORDER BY nama, created_at"
        )
        .select()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris
            .iter()
            .map(baca_ringkasan)
            .collect::<laravel::Result<_>>()
            .map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanPerangkat>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT id::text AS id, nama, terakhir_sinkron_at, token_dicabut_at
             FROM perangkat WHERE id = {id}::uuid"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris
            .as_ref()
            .map(baca_ringkasan)
            .transpose()
            .map_err(GalatPenyimpanan::dari)
    }

    async fn cabut_token(&self, id: &str, waktu: SystemTime) -> Result<bool, GalatPenyimpanan> {
        cabut(id, waktu).await.map_err(GalatPenyimpanan::dari)
    }

    async fn ganti_token(&self, id: &str, hash: &HashToken) -> Result<bool, GalatPenyimpanan> {
        let hash = hash.teks();
        let sekarang = laravel::now().timestamp();
        let diubah = db::query!(
            "UPDATE perangkat
             SET token_hash = {hash}, token_dicabut_at = NULL, updated_at = {sekarang}
             WHERE id = {id}::uuid"
        )
        .update()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        Ok(diubah > 0)
    }

    async fn kenali(&self, hash: &HashToken) -> Result<Option<PerangkatPos>, GalatPenyimpanan> {
        let hash = hash.teks();
        let baris = db::query!(
            "SELECT id::text AS id, nama FROM perangkat
             WHERE token_hash = {hash} AND token_dicabut_at IS NULL"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris
            .as_ref()
            .map(baca_perangkat_pos)
            .transpose()
            .map_err(GalatPenyimpanan::dari)
    }

    async fn catat_sinkron(&self, id: &str, waktu: SystemTime) -> Result<(), GalatPenyimpanan> {
        let waktu = ke_timestamp(waktu).map_err(GalatPenyimpanan::dari)?;
        db::query!("UPDATE perangkat SET terakhir_sinkron_at = {waktu} WHERE id = {id}::uuid")
            .update()
            .await
            .map_err(GalatPenyimpanan::dari)?;
        Ok(())
    }
}

async fn sisipkan(nama: &str, hash: &str) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO perangkat (id, nama, token_hash, created_at, updated_at)
         VALUES ({id}::uuid, {nama}, {hash}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(id)
}

/// Waktu cabut pertama dipertahankan bila token dicabut lagi.
async fn cabut(id: &str, waktu: SystemTime) -> laravel::Result<bool> {
    let waktu = ke_timestamp(waktu)?;
    let diubah = db::query!(
        "UPDATE perangkat
         SET token_dicabut_at = COALESCE(token_dicabut_at, {waktu}), updated_at = {waktu}
         WHERE id = {id}::uuid"
    )
    .update()
    .await?;
    Ok(diubah > 0)
}

fn baca_ringkasan(baris: &AnyRow) -> laravel::Result<RingkasanPerangkat> {
    let sinkron: Option<Timestamp> = baris.try_get("terakhir_sinkron_at")?;
    let dicabut: Option<Timestamp> = baris.try_get("token_dicabut_at")?;
    Ok(RingkasanPerangkat {
        id: baris.try_get("id")?,
        nama: baris.try_get("nama")?,
        terakhir_sinkron_at: sinkron.map(ke_waktu_sistem),
        token_dicabut_at: dicabut.map(ke_waktu_sistem),
    })
}

fn baca_perangkat_pos(baris: &AnyRow) -> laravel::Result<PerangkatPos> {
    Ok(PerangkatPos {
        id: baris.try_get("id")?,
        nama: baris.try_get("nama")?,
    })
}
