//! Query ringkasan beranda (D-68), semuanya dibatasi cakupan (D-55) dan tanpa santri yang dihapus
//! lunak. Angka santri ada di sini; query santri baru dan sebaran wilayah di submodulnya.
//! "Belum lengkap" sama dengan saringan daftar santri di `profil_santri.rs`.

mod santri_baru;
mod sebaran;

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    AngkaSantri, BulanWib, JumlahWilayah, PendaftaranPerBulan, RepositoriRingkasanBeranda,
    SantriBaruTerakhir, TingkatSebaran,
};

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
        santri_baru::didaftarkan_pada(bulan, kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn tahun_pendaftaran_pertama(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<i32>, GalatPenyimpanan> {
        santri_baru::tahun_pertama(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn pendaftaran_per_bulan(
        &self,
        tahun: i32,
        cakupan: &CakupanWilayah,
    ) -> Result<PendaftaranPerBulan, GalatPenyimpanan> {
        santri_baru::per_bulan(tahun, kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn sebaran(
        &self,
        tingkat: TingkatSebaran,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<JumlahWilayah>, GalatPenyimpanan> {
        sebaran::sebaran(tingkat, kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn santri_baru_terakhir(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<SantriBaruTerakhir>, GalatPenyimpanan> {
        santri_baru::santri_baru_terakhir(kabkota(cakupan))
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

fn kabkota(cakupan: &CakupanWilayah) -> Option<&str> {
    cakupan.kode_kabkota().map(|kode| kode.nilai())
}

/// Hasil `count(*)` PostgreSQL (bigint) sebagai jumlah.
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
