//! Query yang hanya menghitung santri baru (D-68): santri yang tidak dibuat oleh impor. Impor
//! membuat santri untuk baris berstatus `baru` dan `perlu_cek` (D-70); baris `diperbarui`
//! menunjuk santri yang sudah ada, jadi tidak mengubah asal santri itu.

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::bersama::Tanggal;
use crate::features::santri::domain::{
    BATAS_DAFTAR_BERANDA, BulanWib, PendaftaranPerBulan, SantriBaruTerakhir,
};
use crate::waktu::{awal_hari_wib, ke_timestamp, ke_waktu_sistem};

use super::ke_u64;

/// Awal (pukul 00.00 WIB) tanggal 1 bulan itu.
fn awal_bulan(tahun: i32, bulan: u8) -> laravel::Result<Timestamp> {
    let tanggal = Date::new(i16::try_from(tahun)?, i8::try_from(bulan)?, 1)?;
    ke_timestamp(awal_hari_wib(tanggal)?)
}

pub(super) async fn didaftarkan_pada(
    bulan: BulanWib,
    kabkota: Option<&str>,
) -> laravel::Result<u64> {
    let mulai = awal_bulan(bulan.tahun(), bulan.bulan())?;
    let berikutnya = bulan.berikutnya();
    let sebelum = awal_bulan(berikutnya.tahun(), berikutnya.bulan())?;
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND s.created_at >= {mulai} AND s.created_at < {sebelum}
           AND NOT EXISTS (SELECT 1 FROM impor_baris b
                           WHERE b.santri_id = s.id AND b.status IN ('baru', 'perlu_cek'))"
    )
    .scalar()
    .await?;
    ke_u64(jumlah.unwrap_or_default())
}

pub(super) async fn tahun_pertama(kabkota: Option<&str>) -> laravel::Result<Option<i32>> {
    let pertama: Option<Option<Timestamp>> = db::query!(
        "SELECT min(s.created_at) FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND NOT EXISTS (SELECT 1 FROM impor_baris b
                           WHERE b.santri_id = s.id AND b.status IN ('baru', 'perlu_cek'))"
    )
    .scalar()
    .await?;
    let tahun = |waktu: Timestamp| Tanggal::wib_pada(ke_waktu_sistem(waktu)).tahun();
    Ok(pertama.flatten().map(tahun))
}

/// Bulan dihitung dalam WIB: waktu UTC ditambah 7 jam.
pub(super) async fn per_bulan(
    tahun: i32,
    kabkota: Option<&str>,
) -> laravel::Result<PendaftaranPerBulan> {
    let mulai = awal_bulan(tahun, 1)?;
    let sebelum = awal_bulan(tahun + 1, 1)?;
    let baris = baris_per_bulan(mulai, sebelum, kabkota).await?;
    let mut hasil = [0; 12];
    for satu in &baris {
        let bulan: i32 = satu.try_get("bulan")?;
        if let Some(jumlah) = hasil.get_mut(usize::try_from(bulan - 1)?) {
            *jumlah = ke_u64(satu.try_get("jumlah")?)?;
        }
    }
    Ok(hasil)
}

async fn baris_per_bulan(
    mulai: Timestamp,
    sebelum: Timestamp,
    kabkota: Option<&str>,
) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT extract(month FROM (s.created_at AT TIME ZONE 'UTC') + interval '7 hours')::int
                    AS bulan,
                count(*) AS jumlah
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND s.created_at >= {mulai} AND s.created_at < {sebelum}
           AND NOT EXISTS (SELECT 1 FROM impor_baris b
                           WHERE b.santri_id = s.id AND b.status IN ('baru', 'perlu_cek'))
         GROUP BY 1"
    )
    .select()
    .await
}

pub(super) async fn santri_baru_terakhir(
    kabkota: Option<&str>,
) -> laravel::Result<Vec<SantriBaruTerakhir>> {
    let batas = i64::try_from(BATAS_DAFTAR_BERANDA)?;
    let baris = db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, k.nama AS nama_kabkota, s.created_at
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND NOT EXISTS (SELECT 1 FROM impor_baris b
                           WHERE b.santri_id = s.id AND b.status IN ('baru', 'perlu_cek'))
         ORDER BY s.created_at DESC, s.id DESC LIMIT {batas}"
    )
    .select()
    .await?;
    baris.iter().map(baca_santri_baru).collect()
}

fn baca_santri_baru(baris: &AnyRow) -> laravel::Result<SantriBaruTerakhir> {
    let didaftarkan: Timestamp = baris.try_get("created_at")?;
    Ok(SantriBaruTerakhir {
        id: baris.try_get("id")?,
        nomor: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        nama_kabkota: baris.try_get("nama_kabkota")?,
        didaftarkan: ke_waktu_sistem(didaftarkan),
    })
}
