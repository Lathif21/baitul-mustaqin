//! Query ringkasan beranda (D-68), semuanya dibatasi cakupan (D-55) dan tanpa santri yang dihapus
//! lunak. Santri baru = santri yang tidak dibuat oleh impor (tidak ada `impor_baris` berstatus
//! `baru` yang menunjuknya). "Belum lengkap" sama dengan saringan daftar santri di
//! `profil_santri.rs`.

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    AngkaSantri, BATAS_DAFTAR_BERANDA, BulanWib, JumlahWilayah, PendaftaranPerBulan,
    RepositoriRingkasanBeranda, SantriBaruTerakhir, TingkatSebaran,
};
use crate::waktu::{awal_hari_wib, ke_timestamp, ke_waktu_sistem};

pub struct RepositoriRingkasanBerandaDatabase;

impl RepositoriRingkasanBeranda for RepositoriRingkasanBerandaDatabase {
    async fn angka(&self, cakupan: &CakupanWilayah) -> Result<AngkaSantri, GalatPenyimpanan> {
        angka(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn didaftarkan_pada(
        &self,
        bulan: BulanWib,
        cakupan: &CakupanWilayah,
    ) -> Result<u64, GalatPenyimpanan> {
        didaftarkan_pada(bulan, kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn tahun_pendaftaran_pertama(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<i32>, GalatPenyimpanan> {
        tahun_pertama(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn pendaftaran_per_bulan(
        &self,
        tahun: i32,
        cakupan: &CakupanWilayah,
    ) -> Result<PendaftaranPerBulan, GalatPenyimpanan> {
        per_bulan(tahun, kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn sebaran(
        &self,
        tingkat: TingkatSebaran,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<JumlahWilayah>, GalatPenyimpanan> {
        let baris = match tingkat {
            TingkatSebaran::Kabkota => sebaran_kabkota(kabkota(cakupan)).await,
            TingkatSebaran::Kecamatan => sebaran_kecamatan(kabkota(cakupan)).await,
        };
        let baca = |baris: Vec<AnyRow>| baris.iter().map(baca_jumlah_wilayah).collect();
        baris.and_then(baca).map_err(GalatPenyimpanan::dari)
    }

    async fn santri_baru_terakhir(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<SantriBaruTerakhir>, GalatPenyimpanan> {
        santri_baru_terakhir(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

fn kabkota(cakupan: &CakupanWilayah) -> Option<&str> {
    cakupan.kode_kabkota().map(|kode| kode.nilai())
}

fn ke_u64(jumlah: i64) -> laravel::Result<u64> {
    Ok(u64::try_from(jumlah)?)
}

async fn angka(kabkota: Option<&str>) -> laravel::Result<AngkaSantri> {
    let baris = baris_angka(kabkota)
        .await?
        .ok_or_else(|| laravel::Error::msg("hitungan santri tidak kembali"))?;
    let ambil = |kolom: &str| baris.try_get::<i64>(kolom).and_then(ke_u64);
    Ok(AngkaSantri {
        total: ambil("total")?,
        putra: ambil("putra")?,
        putri: ambil("putri")?,
        belum_lengkap: ambil("belum_lengkap")?,
    })
}

async fn baris_angka(kabkota: Option<&str>) -> laravel::Result<Option<AnyRow>> {
    db::query!(
        "SELECT count(*) AS total,
                count(*) FILTER (WHERE s.jenis_kelamin = 'L') AS putra,
                count(*) FILTER (WHERE s.jenis_kelamin = 'P') AS putri,
                count(*) FILTER (WHERE s.foto_path IS NULL OR s.nik IS NULL
                                    OR s.jumlah_kedatangan_sebelumnya IS NULL) AS belum_lengkap
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select_one()
    .await
}

/// Awal (pukul 00.00 WIB) tanggal 1 bulan itu.
fn awal_bulan(tahun: i32, bulan: u8) -> laravel::Result<Timestamp> {
    let tanggal = Date::new(i16::try_from(tahun)?, i8::try_from(bulan)?, 1)?;
    ke_timestamp(awal_hari_wib(tanggal)?)
}

async fn didaftarkan_pada(bulan: BulanWib, kabkota: Option<&str>) -> laravel::Result<u64> {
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
                           WHERE b.santri_id = s.id AND b.status = 'baru')"
    )
    .scalar()
    .await?;
    ke_u64(jumlah.unwrap_or_default())
}

async fn tahun_pertama(kabkota: Option<&str>) -> laravel::Result<Option<i32>> {
    let pertama: Option<Option<Timestamp>> = db::query!(
        "SELECT min(s.created_at) FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND NOT EXISTS (SELECT 1 FROM impor_baris b
                           WHERE b.santri_id = s.id AND b.status = 'baru')"
    )
    .scalar()
    .await?;
    let tahun = |waktu: Timestamp| Tanggal::wib_pada(ke_waktu_sistem(waktu)).tahun();
    Ok(pertama.flatten().map(tahun))
}

/// Bulan dihitung dalam WIB: waktu UTC ditambah 7 jam.
async fn per_bulan(tahun: i32, kabkota: Option<&str>) -> laravel::Result<PendaftaranPerBulan> {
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
                           WHERE b.santri_id = s.id AND b.status = 'baru')
         GROUP BY 1"
    )
    .select()
    .await
}

async fn sebaran_kabkota(kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
    let batas = i64::try_from(BATAS_DAFTAR_BERANDA)?;
    db::query!(
        "SELECT k.nama, count(*) AS jumlah
         FROM santri s
         JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
         GROUP BY k.kode, k.nama
         ORDER BY jumlah DESC, k.nama LIMIT {batas}"
    )
    .select()
    .await
}

/// Santri data lama yang desanya belum cocok tidak punya kecamatan dan tidak ikut sebaran.
async fn sebaran_kecamatan(kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
    let batas = i64::try_from(BATAS_DAFTAR_BERANDA)?;
    db::query!(
        "SELECT kc.nama, count(*) AS jumlah
         FROM santri s
         JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         JOIN wilayah ds ON ds.kode = d.kode_desa
         JOIN wilayah kc ON kc.kode = ds.kode_induk
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
         GROUP BY kc.kode, kc.nama
         ORDER BY jumlah DESC, kc.nama LIMIT {batas}"
    )
    .select()
    .await
}

fn baca_jumlah_wilayah(baris: &AnyRow) -> laravel::Result<JumlahWilayah> {
    Ok(JumlahWilayah {
        nama: baris.try_get("nama")?,
        jumlah: ke_u64(baris.try_get("jumlah")?)?,
    })
}

async fn santri_baru_terakhir(kabkota: Option<&str>) -> laravel::Result<Vec<SantriBaruTerakhir>> {
    let batas = i64::try_from(BATAS_DAFTAR_BERANDA)?;
    let baris = db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, k.nama AS nama_kabkota, s.created_at
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND NOT EXISTS (SELECT 1 FROM impor_baris b
                           WHERE b.santri_id = s.id AND b.status = 'baru')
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
