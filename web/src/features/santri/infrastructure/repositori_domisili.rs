//! Domisili santri di PostgreSQL: pindah domisili dan koreksi alamat (SAN-04, D-62).

use laravel::db::{self, AnyRow};
use laravel::time::civil::Date;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    AlamatDomisili, AlamatRapi, DomisiliPindahan, DomisiliTerkini, RepositoriDomisili,
    RiwayatDomisili,
};
use crate::features::wilayah::domain::KodeWilayah;
use crate::waktu::{ke_date, ke_tanggal};

use super::pencarian_santri::baca_domisili;

pub struct RepositoriDomisiliDatabase;

impl RepositoriDomisili for RepositoriDomisiliDatabase {
    async fn terkini(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<DomisiliTerkini>, GalatPenyimpanan> {
        let terkini = kunci_terkini(santri_id, cakupan).await;
        terkini.map_err(GalatPenyimpanan::dari)
    }

    async fn pindah(&self, pindahan: &DomisiliPindahan) -> Result<(), GalatPenyimpanan> {
        let hasil = db::transaction(async |_| {
            tutup(&pindahan.lama_id, &pindahan.lama_berlaku_sampai).await?;
            sisipkan(&DomisiliDisisipkan {
                santri_id: &pindahan.santri_id,
                kode_desa: &pindahan.baru.kode_desa,
                kode_kabkota: &pindahan.baru.kode_kabkota,
                alamat: &pindahan.baru.alamat,
                berlaku_sejak: &pindahan.berlaku_sejak,
            })
            .await
        });
        hasil.await.map_err(GalatPenyimpanan::dari)
    }

    async fn koreksi(
        &self,
        domisili_id: &str,
        alamat: &AlamatDomisili,
    ) -> Result<(), GalatPenyimpanan> {
        ubah(domisili_id, alamat)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

/// Baris terkini dikunci sampai transaksi selesai: perubahan domisili bersamaan menunggu.
async fn kunci_terkini(
    santri_id: &str,
    cakupan: &CakupanWilayah,
) -> laravel::Result<Option<DomisiliTerkini>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    let baris = db::query!(
        "SELECT d.id::text AS id, d.kode_kabkota, d.berlaku_sejak
         FROM domisili d JOIN santri s ON s.id = d.santri_id
         WHERE d.santri_id = {santri_id}::uuid AND d.berlaku_sampai IS NULL
           AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
         FOR UPDATE OF d"
    )
    .select_one()
    .await?;
    baris.as_ref().map(baca_terkini).transpose()
}

fn baca_terkini(baris: &AnyRow) -> laravel::Result<DomisiliTerkini> {
    let kode_kabkota: String = baris.try_get("kode_kabkota")?;
    let berlaku_sejak: Date = baris.try_get("berlaku_sejak")?;
    Ok(DomisiliTerkini {
        id: baris.try_get("id")?,
        kode_kabkota: KodeWilayah::dari(&kode_kabkota)?,
        berlaku_sejak: ke_tanggal(berlaku_sejak)?,
    })
}

async fn tutup(domisili_id: &str, sampai: &Tanggal) -> laravel::Result<()> {
    let sampai = ke_date(sampai)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "UPDATE domisili SET berlaku_sampai = {sampai}, updated_at = {sekarang}
         WHERE id = {domisili_id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}

async fn ubah(domisili_id: &str, alamat: &AlamatDomisili) -> laravel::Result<()> {
    let (desa, kabkota) = (alamat.kode_desa.nilai(), alamat.kode_kabkota.nilai());
    let rapi = &alamat.alamat;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "UPDATE domisili SET kode_desa = {desa}, kode_kabkota = {kabkota},
                alamat_detail = {rapi.alamat_detail}, rt = {rapi.rt}, rw = {rapi.rw},
                updated_at = {sekarang}
         WHERE id = {domisili_id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}

/// Satu baris domisili terkini baru: domisili pertama (SAN-01) atau hasil pindah (SAN-04).
pub(super) struct DomisiliDisisipkan<'a> {
    pub santri_id: &'a str,
    pub kode_desa: &'a KodeWilayah,
    pub kode_kabkota: &'a KodeWilayah,
    pub alamat: &'a AlamatRapi,
    pub berlaku_sejak: &'a Tanggal,
}

pub(super) async fn sisipkan(domisili: &DomisiliDisisipkan<'_>) -> laravel::Result<()> {
    let id = laravel::str::uuid7().to_string();
    let (santri_id, alamat) = (domisili.santri_id, domisili.alamat);
    let (desa, kabkota) = (domisili.kode_desa.nilai(), domisili.kode_kabkota.nilai());
    let sejak = ke_date(domisili.berlaku_sejak)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO domisili (id, santri_id, kode_desa, kode_kabkota, alamat_detail, rt, rw,
                berlaku_sejak, created_at, updated_at)
         VALUES ({id}::uuid, {santri_id}::uuid, {desa}, {kabkota}, {alamat.alamat_detail},
                {alamat.rt}, {alamat.rw}, {sejak}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

/// Riwayat domisili santri, terbaru lebih dulu (SAN-04). Dipanggil setelah santri itu lolos
/// pemeriksaan cakupan.
pub(super) async fn riwayat_domisili(santri_id: &str) -> laravel::Result<Vec<RiwayatDomisili>> {
    let baris = db::query!(
        "SELECT d.kode_desa, d.alamat_detail, d.rt, d.rw, d.berlaku_sejak, d.berlaku_sampai,
                k.nama AS nama_kabkota, kc.nama AS nama_kecamatan, ds.nama AS nama_desa
         FROM domisili d
         JOIN wilayah k ON k.kode = d.kode_kabkota
         LEFT JOIN wilayah ds ON ds.kode = d.kode_desa
         LEFT JOIN wilayah kc ON kc.kode = ds.kode_induk
         WHERE d.santri_id = {santri_id}::uuid
         ORDER BY d.berlaku_sejak DESC"
    )
    .select()
    .await?;
    baris.iter().map(baca_riwayat).collect()
}

fn baca_riwayat(baris: &AnyRow) -> laravel::Result<RiwayatDomisili> {
    let sejak: Date = baris.try_get("berlaku_sejak")?;
    let sampai: Option<Date> = baris.try_get("berlaku_sampai")?;
    let domisili = baca_domisili(baris)?;
    Ok(RiwayatDomisili {
        domisili: domisili.ok_or_else(|| laravel::Error::msg("domisili tanpa kab/kota"))?,
        berlaku_sejak: ke_tanggal(sejak)?,
        berlaku_sampai: sampai.map(ke_tanggal).transpose()?,
    })
}
