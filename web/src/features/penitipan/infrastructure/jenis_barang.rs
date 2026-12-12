//! Jenis barang di PostgreSQL. Nama unik tanpa membedakan huruf besar/kecil dijaga
//! `jenis_barang_nama_unique`.

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::penitipan::domain::{
    GagalSimpanJenisBarang, RepositoriJenisBarang, RepositoriJenisBarangPerangkat,
    RingkasanJenisBarang,
};

#[derive(Clone, Copy)]
pub struct RepositoriJenisBarangDatabase;

impl RepositoriJenisBarang for RepositoriJenisBarangDatabase {
    async fn daftar(&self) -> Result<Vec<RingkasanJenisBarang>, GalatPenyimpanan> {
        let baris =
            db::query!("SELECT id::text AS id, nama FROM jenis_barang ORDER BY lower(nama)")
                .select()
                .await
                .map_err(GalatPenyimpanan::dari)?;
        let jenis = baris.iter().map(baca_jenis).collect::<laravel::Result<_>>();
        jenis.map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanJenisBarang>, GalatPenyimpanan> {
        let baris =
            db::query!("SELECT id::text AS id, nama FROM jenis_barang WHERE id = {id}::uuid")
                .select_one()
                .await
                .map_err(GalatPenyimpanan::dari)?;
        baris
            .as_ref()
            .map(baca_jenis)
            .transpose()
            .map_err(GalatPenyimpanan::dari)
    }

    async fn buat(&self, nama: &str) -> Result<String, GagalSimpanJenisBarang> {
        let hasil = db::transaction(async |_| sisipkan(nama).await).await;
        hasil.map_err(galat_simpan)
    }

    async fn ganti_nama(&self, id: &str, nama: &str) -> Result<(), GagalSimpanJenisBarang> {
        let hasil = db::transaction(async |_| perbarui(id, nama).await).await;
        if hasil.map_err(galat_simpan)? == 0 {
            return Err(GagalSimpanJenisBarang::TidakDitemukan);
        }
        Ok(())
    }
}

impl RepositoriJenisBarangPerangkat for RepositoriJenisBarangDatabase {
    async fn id_server(&self, id_perangkat: &str) -> Result<Option<String>, GalatPenyimpanan> {
        db::query!(
            "SELECT id::text FROM jenis_barang WHERE id = {id_perangkat}::uuid
             UNION ALL
             SELECT jenis_barang_id::text FROM jenis_barang_alias WHERE id = {id_perangkat}::uuid"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)
    }

    async fn temukan_nama(&self, nama: &str) -> Result<Option<String>, GalatPenyimpanan> {
        db::query!(
            "SELECT id::text FROM jenis_barang WHERE lower(btrim(nama)) = lower(btrim({nama}))"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)
    }

    async fn buat_dengan_id(
        &self,
        jenis: &RingkasanJenisBarang,
    ) -> Result<(), GagalSimpanJenisBarang> {
        let hasil = db::transaction(async |_| sisipkan_dengan_id(jenis).await).await;
        hasil.map_err(galat_simpan)
    }

    async fn tambah_alias(
        &self,
        id_perangkat: &str,
        jenis_barang_id: &str,
    ) -> Result<(), GalatPenyimpanan> {
        let sekarang = laravel::now().timestamp();
        db::query!(
            "INSERT INTO jenis_barang_alias (id, jenis_barang_id, created_at, updated_at)
             VALUES ({id_perangkat}::uuid, {jenis_barang_id}::uuid, {sekarang}, {sekarang})"
        )
        .insert()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        Ok(())
    }
}

async fn sisipkan(nama: &str) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    sisipkan_dengan_id(&RingkasanJenisBarang {
        id: id.clone(),
        nama: nama.to_owned(),
    })
    .await?;
    Ok(id)
}

async fn sisipkan_dengan_id(jenis: &RingkasanJenisBarang) -> laravel::Result<()> {
    let (id, nama) = (&jenis.id, &jenis.nama);
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO jenis_barang (id, nama, created_at, updated_at)
         VALUES ({id}::uuid, {nama}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn perbarui(id: &str, nama: &str) -> laravel::Result<u64> {
    let sekarang = laravel::now().timestamp();
    db::query!(
        "UPDATE jenis_barang SET nama = {nama}, updated_at = {sekarang} WHERE id = {id}::uuid"
    )
    .update()
    .await
}

fn galat_simpan(galat: laravel::Error) -> GagalSimpanJenisBarang {
    if db::is_unique_violation(&galat) {
        return GagalSimpanJenisBarang::NamaSudahAda;
    }
    GagalSimpanJenisBarang::Penyimpanan(GalatPenyimpanan::dari(galat))
}

fn baca_jenis(baris: &AnyRow) -> laravel::Result<RingkasanJenisBarang> {
    Ok(RingkasanJenisBarang {
        id: baris.try_get("id")?,
        nama: baris.try_get("nama")?,
    })
}
