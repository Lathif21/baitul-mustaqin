//! Calon duplikat santri (SAN-07, D-72): deteksi saat santri dibuat atau dilengkapi, dan daftar
//! pasangan terbuka dalam cakupan (D-55).

use std::collections::HashMap;

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    AlasanDuplikat, BATAS_DAFTAR_DUPLIKAT, CalonDuplikat, Penggabungan, RepositoriCalonDuplikat,
    RingkasanSantri,
};

use super::gabung_santri;
use super::pencarian_santri::baca_ringkasan;

pub struct RepositoriCalonDuplikatDatabase;

impl RepositoriCalonDuplikat for RepositoriCalonDuplikatDatabase {
    async fn daftar_terbuka(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<CalonDuplikat>, GalatPenyimpanan> {
        pasangan_terbuka(None, cakupan)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn terbuka(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<CalonDuplikat>, GalatPenyimpanan> {
        let pasangan = pasangan_terbuka(Some(id), cakupan).await;
        Ok(pasangan.map_err(GalatPenyimpanan::dari)?.into_iter().next())
    }

    async fn tandai_bukan_duplikat(
        &self,
        calon_id: &str,
        oleh: &str,
    ) -> Result<bool, GalatPenyimpanan> {
        gabung_santri::tutup_pasangan(calon_id, "bukan_duplikat", oleh)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn gabungkan(
        &self,
        gabungan: &Penggabungan,
        oleh: &str,
    ) -> Result<bool, GalatPenyimpanan> {
        gabung_santri::gabungkan(gabungan, oleh)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

/// Mencatat pasangan baru untuk santri itu; pasangan yang sudah ada, termasuk yang sudah
/// diputuskan, tidak dibuka lagi. Alasan NIK dicatat lebih dulu bila keduanya berlaku.
pub(super) async fn catat_untuk(santri_id: &str) -> laravel::Result<()> {
    catat_nik_sama(santri_id).await?;
    catat_nama_tanggal_lahir_sama(santri_id).await
}

/// NIK dibanding dengan identitas lama ke dua arah (NIK sendiri unik di antara santri aktif).
async fn catat_nik_sama(santri_id: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO calon_duplikat
            (id, santri_a_id, santri_b_id, alasan, status, created_at, updated_at)
         SELECT uuidv7(), least(s.id, o.id), greatest(s.id, o.id), 'nik', 'terbuka', now(), now()
         FROM santri s JOIN santri o ON o.id <> s.id AND o.deleted_at IS NULL
             AND (o.nik = btrim(s.nomor_identitas_lama) OR btrim(o.nomor_identitas_lama) = s.nik)
         WHERE s.id = {santri_id}::uuid AND s.deleted_at IS NULL
         ON CONFLICT (santri_a_id, santri_b_id) DO NOTHING"
    )
    .update()
    .await
    .map(drop)
}

/// Nama dibanding longgar: spasi dirapikan, huruf besar/kecil diabaikan (seperti D-71).
async fn catat_nama_tanggal_lahir_sama(santri_id: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO calon_duplikat
            (id, santri_a_id, santri_b_id, alasan, status, created_at, updated_at)
         SELECT uuidv7(), least(s.id, o.id), greatest(s.id, o.id), 'nama_tanggal_lahir',
                'terbuka', now(), now()
         FROM santri s JOIN santri o ON o.tanggal_lahir = s.tanggal_lahir AND o.id <> s.id
         WHERE s.id = {santri_id}::uuid AND s.deleted_at IS NULL AND o.deleted_at IS NULL
           AND lower(regexp_replace(btrim(o.nama), '[[:space:]]+', ' ', 'g'))
             = lower(regexp_replace(btrim(s.nama), '[[:space:]]+', ' ', 'g'))
         ON CONFLICT (santri_a_id, santri_b_id) DO NOTHING"
    )
    .update()
    .await
    .map(drop)
}

/// ID pasangan dan kedua santrinya, sebelum ringkasan santri dimuat.
struct PasanganTerpilih {
    id: String,
    alasan: AlasanDuplikat,
    santri_a_id: String,
    santri_b_id: String,
}

async fn pasangan_terbuka(
    id: Option<&str>,
    cakupan: &CakupanWilayah,
) -> laravel::Result<Vec<CalonDuplikat>> {
    let terpilih = pilih_pasangan(id, cakupan)
        .await?
        .iter()
        .map(baca_terpilih)
        .collect::<laravel::Result<Vec<_>>>()?;
    let santri = ringkasan_santri(&terpilih).await?;
    terpilih
        .into_iter()
        .map(|pasangan| lengkapi_pasangan(pasangan, &santri))
        .collect()
}

/// DPD hanya melihat pasangan yang kedua santrinya berdomisili terkini di wilayahnya.
async fn pilih_pasangan(
    id: Option<&str>,
    cakupan: &CakupanWilayah,
) -> laravel::Result<Vec<AnyRow>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    let batas = i64::from(BATAS_DAFTAR_DUPLIKAT);
    db::query!(
        "SELECT c.id::text AS id, c.alasan, c.santri_a_id::text AS a, c.santri_b_id::text AS b
         FROM calon_duplikat c
         JOIN santri sa ON sa.id = c.santri_a_id AND sa.deleted_at IS NULL
         JOIN santri sb ON sb.id = c.santri_b_id AND sb.deleted_at IS NULL
         WHERE c.status = 'terbuka' AND ({id}::uuid IS NULL OR c.id = {id}::uuid)
           AND ({kabkota}::text IS NULL OR 2 = (
               SELECT count(*) FROM domisili d
               WHERE d.santri_id IN (c.santri_a_id, c.santri_b_id)
                 AND d.berlaku_sampai IS NULL AND d.kode_kabkota = {kabkota}))
         ORDER BY c.created_at, c.id
         LIMIT {batas}"
    )
    .select()
    .await
}

fn baca_terpilih(baris: &AnyRow) -> laravel::Result<PasanganTerpilih> {
    let alasan: String = baris.try_get("alasan")?;
    Ok(PasanganTerpilih {
        id: baris.try_get("id")?,
        alasan: AlasanDuplikat::dari_kode(&alasan)
            .ok_or_else(|| laravel::Error::msg("alasan calon duplikat tidak dikenal"))?,
        santri_a_id: baris.try_get("a")?,
        santri_b_id: baris.try_get("b")?,
    })
}

async fn ringkasan_santri(
    terpilih: &[PasanganTerpilih],
) -> laravel::Result<HashMap<String, RingkasanSantri>> {
    let id_santri = json_id_santri(terpilih)?;
    let baris = db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                k.nama AS nama_kabkota
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.id IN (SELECT jsonb_array_elements_text({id_santri}::jsonb)::uuid)"
    )
    .select()
    .await?;
    baris
        .iter()
        .map(|satu| Ok((satu.try_get("id")?, baca_ringkasan(satu)?)))
        .collect()
}

/// ID semua santri pasangan sebagai larik JSON, untuk satu parameter query.
fn json_id_santri(terpilih: &[PasanganTerpilih]) -> laravel::Result<String> {
    let id_santri: Vec<&str> = terpilih
        .iter()
        .flat_map(|p| [p.santri_a_id.as_str(), p.santri_b_id.as_str()])
        .collect();
    Ok(serde_json::to_string(&id_santri)?)
}

fn lengkapi_pasangan(
    pasangan: PasanganTerpilih,
    santri: &HashMap<String, RingkasanSantri>,
) -> laravel::Result<CalonDuplikat> {
    let ambil = |id: &str| {
        santri
            .get(id)
            .cloned()
            .ok_or_else(|| laravel::Error::msg("santri calon duplikat tidak terbaca"))
    };
    Ok(CalonDuplikat {
        santri_a: ambil(&pasangan.santri_a_id)?,
        santri_b: ambil(&pasangan.santri_b_id)?,
        id: pasangan.id,
        alasan: pasangan.alasan,
    })
}
