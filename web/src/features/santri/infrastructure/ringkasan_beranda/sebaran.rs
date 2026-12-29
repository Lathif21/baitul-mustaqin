//! Query sebaran wilayah beranda (D-68): wilayah dengan santri terbanyak, data lama ikut dihitung.

use laravel::db::{self, AnyRow};

use crate::features::santri::domain::{BATAS_DAFTAR_BERANDA, JumlahWilayah, TingkatSebaran};

use super::ke_u64;

pub(super) async fn sebaran(
    tingkat: TingkatSebaran,
    kabkota: Option<&str>,
) -> laravel::Result<Vec<JumlahWilayah>> {
    let baris = match tingkat {
        TingkatSebaran::Kabkota => per_kabkota(kabkota).await?,
        TingkatSebaran::Kecamatan => per_kecamatan(kabkota).await?,
    };
    baris.iter().map(baca_jumlah_wilayah).collect()
}

async fn per_kabkota(kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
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
async fn per_kecamatan(kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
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
