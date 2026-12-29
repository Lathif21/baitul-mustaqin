//! Kejadian penitipan di PostgreSQL (TTP-04, D-85).

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::penitipan::domain::{
    JenisKejadian, KejadianBaru, KejadianTercatat, PenitipanUntukKejadian,
    RepositoriKejadianPenitipan,
};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

#[derive(Clone, Copy)]
pub struct RepositoriKejadianPenitipanDatabase;

impl RepositoriKejadianPenitipan for RepositoriKejadianPenitipanDatabase {
    async fn temukan(
        &self,
        penitipan_id: &str,
    ) -> Result<Option<PenitipanUntukKejadian>, GalatPenyimpanan> {
        let baris = pilih_penitipan(penitipan_id).await;
        let baris = baris.map_err(GalatPenyimpanan::dari)?;
        let penitipan = baris.as_ref().map(baca_penitipan).transpose();
        penitipan.map_err(GalatPenyimpanan::dari)
    }

    async fn kejadian(
        &self,
        penitipan_id: &str,
    ) -> Result<Vec<KejadianTercatat>, GalatPenyimpanan> {
        let semua = pilih_kejadian(penitipan_id).await;
        let semua = semua.map_err(GalatPenyimpanan::dari)?;
        let kejadian: laravel::Result<Vec<_>> = semua.iter().map(baca_kejadian).collect();
        kejadian.map_err(GalatPenyimpanan::dari)
    }

    async fn simpan(&self, kejadian: &KejadianBaru) -> Result<(), GalatPenyimpanan> {
        sisipkan(kejadian).await.map_err(GalatPenyimpanan::dari)
    }
}

async fn pilih_penitipan(penitipan_id: &str) -> laravel::Result<Option<AnyRow>> {
    db::query!(
        "SELECT p.id::text AS id, s.id::text AS santri_id, s.nama, s.nomor_santri,
                l.kode AS kode_loker, p.dititipkan_at, p.diambil_at
         FROM penitipan p
         JOIN kedatangan k ON k.id = p.kedatangan_id
         JOIN santri s ON s.id = k.santri_id AND s.deleted_at IS NULL
         JOIN loker l ON l.id = p.loker_id
         WHERE p.id = {penitipan_id}::uuid"
    )
    .select_one()
    .await
}

fn baca_penitipan(baris: &AnyRow) -> laravel::Result<PenitipanUntukKejadian> {
    let diambil: Option<Timestamp> = baris.try_get("diambil_at")?;
    Ok(PenitipanUntukKejadian {
        id: baris.try_get("id")?,
        santri_id: baris.try_get("santri_id")?,
        nama_santri: baris.try_get("nama")?,
        nomor_santri: baris.try_get("nomor_santri")?,
        kode_loker: baris.try_get("kode_loker")?,
        dititipkan_at: ke_waktu_sistem(baris.try_get("dititipkan_at")?),
        diambil_at: diambil.map(ke_waktu_sistem),
    })
}

async fn pilih_kejadian(penitipan_id: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT kp.jenis, kp.keterangan, p.username AS oleh, kp.dicatat_at
         FROM kejadian_penitipan kp LEFT JOIN pengguna p ON p.id = kp.dicatat_oleh
         WHERE kp.penitipan_id = {penitipan_id}::uuid
         ORDER BY kp.dicatat_at DESC, kp.id DESC"
    )
    .select()
    .await
}

fn baca_kejadian(baris: &AnyRow) -> laravel::Result<KejadianTercatat> {
    let kode: String = baris.try_get("jenis")?;
    let jenis = JenisKejadian::dari_kode(&kode)
        .ok_or_else(|| laravel::Error::msg("jenis kejadian tak dikenal"))?;
    Ok(KejadianTercatat {
        jenis,
        keterangan: baris.try_get("keterangan")?,
        oleh: baris.try_get("oleh")?,
        waktu: ke_waktu_sistem(baris.try_get("dicatat_at")?),
    })
}

async fn sisipkan(kejadian: &KejadianBaru) -> laravel::Result<()> {
    let id = laravel::str::uuid7().to_string();
    let (penitipan_id, oleh) = (&kejadian.penitipan_id, &kejadian.oleh);
    let (jenis, keterangan) = (kejadian.jenis.kode(), kejadian.keterangan.teks());
    let waktu = ke_timestamp(kejadian.waktu)?;
    db::query!(
        "INSERT INTO kejadian_penitipan (id, penitipan_id, jenis, keterangan, dicatat_oleh,
                                         dicatat_at, created_at, updated_at)
         VALUES ({id}::uuid, {penitipan_id}::uuid, {jenis}, {keterangan}, {oleh}::uuid,
                 {waktu}, {waktu}, {waktu})"
    )
    .insert()
    .await?;
    Ok(())
}
