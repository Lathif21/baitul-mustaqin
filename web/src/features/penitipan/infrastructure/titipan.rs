//! Penitipan dan barang titipan di PostgreSQL (TTP-01, TTP-03, D-79). Ditulis di dalam transaksi
//! aksi perangkat, bersama kedatangannya.

use laravel::db;
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::penitipan::domain::{
    BarangBaru, PengambilanPada, RepositoriPenitipan, TitipanKedatangan,
};
use crate::features::santri::domain::JenisKelamin;
use crate::waktu::ke_timestamp;

#[derive(Clone, Copy)]
pub struct RepositoriPenitipanDatabase;

impl RepositoriPenitipan for RepositoriPenitipanDatabase {
    async fn jenis_kelamin_loker(
        &self,
        loker_id: &str,
    ) -> Result<Option<JenisKelamin>, GalatPenyimpanan> {
        let kode: Option<String> =
            db::query!("SELECT jenis_kelamin FROM loker WHERE id = {loker_id}::uuid")
                .scalar()
                .await
                .map_err(GalatPenyimpanan::dari)?;
        Ok(kode.as_deref().and_then(JenisKelamin::dari_kode))
    }

    async fn is_kode_tanda_terima_dipakai(&self, kode: &str) -> Result<bool, GalatPenyimpanan> {
        let ada: Option<bool> =
            db::query!("SELECT EXISTS (SELECT 1 FROM penitipan WHERE kode_tanda_terima = {kode})")
                .scalar()
                .await
                .map_err(GalatPenyimpanan::dari)?;
        Ok(ada.unwrap_or_default())
    }

    async fn simpan(&self, titipan: &TitipanKedatangan) -> Result<(), GalatPenyimpanan> {
        let hasil = db::transaction(async |_| sisipkan(titipan).await).await;
        hasil.map_err(GalatPenyimpanan::dari)
    }

    async fn aktif_untuk(&self, kedatangan_id: &str) -> Result<Option<String>, GalatPenyimpanan> {
        db::query!(
            "SELECT id::text FROM penitipan
             WHERE kedatangan_id = {kedatangan_id}::uuid AND diambil_at IS NULL"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)
    }

    async fn ambil(&self, pengambilan: &PengambilanPada) -> Result<(), GalatPenyimpanan> {
        perbarui_ambil(pengambilan)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn sisipkan(titipan: &TitipanKedatangan) -> laravel::Result<()> {
    let sekarang = laravel::now().timestamp();
    sisipkan_penitipan(titipan, sekarang).await?;
    for barang in &titipan.penitipan.barang {
        sisipkan_barang(&titipan.penitipan.id, barang, sekarang).await?;
    }
    Ok(())
}

async fn sisipkan_penitipan(
    titipan: &TitipanKedatangan,
    sekarang: Timestamp,
) -> laravel::Result<()> {
    let penitipan = &titipan.penitipan;
    let (id, kedatangan_id) = (&penitipan.id, &titipan.kedatangan_id);
    let (loker_id, kode) = (&penitipan.loker_id, &penitipan.kode_tanda_terima);
    let dititipkan = ke_timestamp(titipan.dititipkan_at)?;
    db::query!(
        "INSERT INTO penitipan (id, kedatangan_id, loker_id, kode_tanda_terima, dititipkan_at,
                                created_at, updated_at)
         VALUES ({id}::uuid, {kedatangan_id}::uuid, {loker_id}::uuid, {kode}, {dititipkan},
                 {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn sisipkan_barang(
    penitipan_id: &str,
    barang: &BarangBaru,
    sekarang: Timestamp,
) -> laravel::Result<()> {
    let (id, jenis_barang_id, keterangan) =
        (&barang.id, &barang.jenis_barang_id, &barang.keterangan);
    let jumlah = i32::try_from(barang.jumlah)?;
    db::query!(
        "INSERT INTO barang_titipan (id, penitipan_id, jenis_barang_id, jumlah, keterangan,
                                     created_at, updated_at)
         VALUES ({id}::uuid, {penitipan_id}::uuid, {jenis_barang_id}::uuid, {jumlah},
                 {keterangan}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn perbarui_ambil(pengambilan: &PengambilanPada) -> laravel::Result<()> {
    let id = &pengambilan.pengambilan.penitipan_id;
    let cara = pengambilan.pengambilan.cara_ambil.kode();
    let (diambil, sekarang) = (
        ke_timestamp(pengambilan.diambil_at)?,
        laravel::now().timestamp(),
    );
    db::query!(
        "UPDATE penitipan SET diambil_at = {diambil}, cara_ambil = {cara}, updated_at = {sekarang}
         WHERE id = {id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}
