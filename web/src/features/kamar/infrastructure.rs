//! Kamar di PostgreSQL (KMR-01, D-77). Nomor unik tanpa membedakan huruf besar/kecil dijaga
//! indeks `kamar_nomor_unique`.

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::kamar::domain::{
    DataKamar, GagalSimpanKamar, RepositoriKamar, RingkasanKamar,
};
use crate::features::santri::domain::JenisKelamin;

pub struct RepositoriKamarDatabase;

impl RepositoriKamar for RepositoriKamarDatabase {
    async fn daftar(&self) -> Result<Vec<RingkasanKamar>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT id::text AS id, nomor, jenis_kelamin, aktif FROM kamar
             ORDER BY jenis_kelamin, lower(nomor)"
        )
        .select()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        let kamar = baris.iter().map(baca_kamar).collect::<laravel::Result<_>>();
        kamar.map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanKamar>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT id::text AS id, nomor, jenis_kelamin, aktif FROM kamar WHERE id = {id}::uuid"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris
            .as_ref()
            .map(baca_kamar)
            .transpose()
            .map_err(GalatPenyimpanan::dari)
    }

    async fn buat(&self, data: &DataKamar) -> Result<String, GagalSimpanKamar> {
        let hasil = db::transaction(async |_| sisipkan(data).await).await;
        hasil.map_err(galat_simpan)
    }

    async fn ubah(&self, id: &str, data: &DataKamar) -> Result<(), GagalSimpanKamar> {
        let hasil = db::transaction(async |_| perbarui(id, data).await).await;
        ada_atau_galat(hasil.map_err(galat_simpan)?)
    }

    async fn nonaktifkan(&self, id: &str) -> Result<(), GagalSimpanKamar> {
        ada_atau_galat(atur_aktif(id, false).await.map_err(galat_simpan)?)
    }

    async fn aktifkan(&self, id: &str) -> Result<(), GagalSimpanKamar> {
        ada_atau_galat(atur_aktif(id, true).await.map_err(galat_simpan)?)
    }
}

async fn sisipkan(data: &DataKamar) -> laravel::Result<String> {
    let id = laravel::str::uuid7().to_string();
    let (nomor, jenis) = (&data.nomor, data.jenis_kelamin.kode());
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO kamar (id, nomor, jenis_kelamin, created_at, updated_at)
         VALUES ({id}::uuid, {nomor}, {jenis}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(id)
}

async fn perbarui(id: &str, data: &DataKamar) -> laravel::Result<u64> {
    let (nomor, jenis) = (&data.nomor, data.jenis_kelamin.kode());
    let sekarang = laravel::now().timestamp();
    db::query!(
        "UPDATE kamar SET nomor = {nomor}, jenis_kelamin = {jenis}, updated_at = {sekarang}
         WHERE id = {id}::uuid"
    )
    .update()
    .await
}

/// Nilai `aktif` yang sama tidak menulis ulang, agar `updated_at` (cursor pos) tidak bergerak.
async fn atur_aktif(id: &str, aktif: bool) -> laravel::Result<u64> {
    let sekarang = laravel::now().timestamp();
    let ada: Option<bool> = db::query!("SELECT true FROM kamar WHERE id = {id}::uuid")
        .scalar()
        .await?;
    db::query!(
        "UPDATE kamar SET aktif = {aktif}, updated_at = {sekarang}
         WHERE id = {id}::uuid AND aktif <> {aktif}"
    )
    .update()
    .await?;
    Ok(u64::from(ada.is_some()))
}

fn ada_atau_galat(diubah: u64) -> Result<(), GagalSimpanKamar> {
    if diubah == 0 {
        return Err(GagalSimpanKamar::TidakDitemukan);
    }
    Ok(())
}

fn galat_simpan(galat: laravel::Error) -> GagalSimpanKamar {
    if db::is_unique_violation(&galat) {
        return GagalSimpanKamar::NomorSudahAda;
    }
    GagalSimpanKamar::Penyimpanan(GalatPenyimpanan::dari(galat))
}

fn baca_kamar(baris: &AnyRow) -> laravel::Result<RingkasanKamar> {
    let kode: String = baris.try_get("jenis_kelamin")?;
    let jenis_kelamin = JenisKelamin::dari_kode(&kode)
        .ok_or_else(|| laravel::Error::msg("jenis kelamin kamar tidak dikenal"))?;
    Ok(RingkasanKamar {
        id: baris.try_get("id")?,
        nomor: baris.try_get("nomor")?,
        jenis_kelamin,
        is_aktif: baris.try_get("aktif")?,
    })
}
