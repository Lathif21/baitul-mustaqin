//! Santri Laporan Daerah (LAP-02, D-13, D-34). Pertama dipilih domisili yang dipakai tiap santri
//! (terkini, atau domisili kedatangan terakhir dalam rentang), lalu rinciannya dibaca.

use laravel::db::{self, AnyRow};
use laravel::time::civil::Date;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::RentangWaktu;
use crate::features::laporan::domain::{
    AlamatLaporan, KueriDaerah, RepositoriLaporanDaerah, SantriDaerah,
};
use crate::waktu::{ke_tanggal, ke_timestamp};

use super::baca::{jenis_kelamin, sebelumnya, waktu_opsional};

#[derive(Clone, Copy)]
pub struct RepositoriLaporanDaerahDatabase;

impl RepositoriLaporanDaerah for RepositoriLaporanDaerahDatabase {
    async fn santri(&self, kueri: &KueriDaerah<'_>) -> Result<Vec<SantriDaerah>, GalatPenyimpanan> {
        santri(kueri).await.map_err(GalatPenyimpanan::dari)
    }
}

async fn santri(kueri: &KueriDaerah<'_>) -> laravel::Result<Vec<SantriDaerah>> {
    let kode = kueri.filter.kode().join(",");
    let baris = match &kueri.rentang {
        None => domisili_terkini(&kode).await?,
        Some(rentang) => domisili_dalam_rentang(&kode, rentang, kueri.cakupan).await?,
    };
    rincian(&id_domisili(&baris)?).await
}

async fn domisili_terkini(kode: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT d.id::text AS domisili_id
         FROM santri s JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE (s.deleted_at IS NULL OR s.data_pribadi_dihapus_at IS NOT NULL)
           AND d.kode_kabkota = ANY(string_to_array({kode}, ','))"
    )
    .select()
    .await
}

async fn domisili_dalam_rentang(
    kode: &str,
    rentang: &RentangWaktu,
    cakupan: &CakupanWilayah,
) -> laravel::Result<Vec<AnyRow>> {
    let (awal, akhir) = (ke_timestamp(rentang.awal)?, ke_timestamp(rentang.akhir)?);
    let dpd = cakupan.kode_kabkota().map(|kode| kode.nilai());
    db::query!(
        "SELECT DISTINCT ON (k.santri_id) k.domisili_id::text AS domisili_id
         FROM kedatangan k JOIN santri s ON s.id = k.santri_id
           AND (s.deleted_at IS NULL OR s.data_pribadi_dihapus_at IS NOT NULL)
         JOIN domisili d ON d.id = k.domisili_id
         WHERE k.waktu_masuk >= {awal} AND k.waktu_masuk < {akhir}
           AND d.kode_kabkota = ANY(string_to_array({kode}, ','))
           AND ({dpd}::text IS NULL OR EXISTS (SELECT 1 FROM domisili t WHERE t.santri_id = s.id
                AND t.berlaku_sampai IS NULL AND t.kode_kabkota = {dpd}))
         ORDER BY k.santri_id, k.waktu_masuk DESC"
    )
    .select()
    .await
}

/// ID domisili digabung koma untuk `string_to_array`.
fn id_domisili(baris: &[AnyRow]) -> laravel::Result<String> {
    let id: laravel::Result<Vec<String>> = baris
        .iter()
        .map(|satu| satu.try_get("domisili_id"))
        .collect();
    Ok(id?.join(","))
}

async fn rincian(domisili: &str) -> laravel::Result<Vec<SantriDaerah>> {
    baris_rincian(domisili)
        .await?
        .iter()
        .map(baca_santri)
        .collect()
}

/// Kedatangan terakhir dan jumlah kedatangan di sistem dibaca dalam satu LATERAL. Domisili sudah
/// dipilih tanpa santri yang digabung, jadi santri terhapus di sini adalah santri yang data
/// pribadinya dihapus (D-102): nomornya dikosongkan.
async fn baris_rincian(domisili: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT CASE WHEN s.deleted_at IS NULL THEN s.nomor_santri END nomor_santri, s.nama,
                s.jenis_kelamin, s.tanggal_lahir, s.no_hp, s.email, s.jumlah_kedatangan_sebelumnya,
                d.alamat_detail, d.rt, d.rw, desa.nama AS desa, kec.nama AS kecamatan,
                kab.nama AS kabkota, p.nama AS provinsi, t.waktu_masuk, t.waktu_keluar,
                COALESCE(t.jumlah, 0) AS jumlah_di_sistem
         FROM domisili d JOIN santri s ON s.id = d.santri_id
         LEFT JOIN wilayah desa ON desa.kode = d.kode_desa
         LEFT JOIN wilayah kec ON kec.kode = desa.kode_induk
         JOIN wilayah kab ON kab.kode = d.kode_kabkota JOIN wilayah p ON p.kode = kab.kode_induk
         LEFT JOIN LATERAL (SELECT waktu_masuk, waktu_keluar, count(*) OVER () AS jumlah
                            FROM kedatangan WHERE santri_id = s.id
                            ORDER BY waktu_masuk DESC LIMIT 1) t ON true
         WHERE d.id = ANY(string_to_array({domisili}, ',')::uuid[])
         ORDER BY kab.nama, s.nomor_santri NULLS LAST, s.nama"
    )
    .select()
    .await
}

fn baca_santri(baris: &AnyRow) -> laravel::Result<SantriDaerah> {
    let lahir: Option<Date> = baris.try_get("tanggal_lahir")?;
    let jumlah: i64 = baris.try_get("jumlah_di_sistem")?;
    Ok(SantriDaerah {
        nomor_santri: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        jenis_kelamin: jenis_kelamin(baris)?,
        tanggal_lahir: lahir.map(ke_tanggal).transpose()?,
        alamat: baca_alamat(baris)?,
        no_hp: baris.try_get("no_hp")?,
        email: baris.try_get("email")?,
        masuk_terakhir: waktu_opsional(baris, "waktu_masuk")?,
        keluar_terakhir: waktu_opsional(baris, "waktu_keluar")?,
        sebelumnya: sebelumnya(baris)?,
        jumlah_di_sistem: u32::try_from(jumlah)?,
    })
}

fn baca_alamat(baris: &AnyRow) -> laravel::Result<AlamatLaporan> {
    Ok(AlamatLaporan {
        alamat_detail: baris.try_get("alamat_detail")?,
        rt: baris.try_get("rt")?,
        rw: baris.try_get("rw")?,
        desa: baris.try_get("desa")?,
        kecamatan: baris.try_get("kecamatan")?,
        kabkota: baris.try_get("kabkota")?,
        provinsi: baris.try_get("provinsi")?,
    })
}
