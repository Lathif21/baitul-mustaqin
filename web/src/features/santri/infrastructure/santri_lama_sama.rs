//! Impor ulang (IMP-07, D-71): mencari santri hasil impor sebelumnya dengan kunci yang sama, lalu
//! mengisi field yang masih kosong tanpa menimpa isian yang sudah ada.

use laravel::db::{self, AnyRow};

use crate::features::santri::domain::{KunciSantriLama, SantriLamaAda, SantriLamaBaru};
use crate::features::wilayah::domain::KodeWilayah;
use crate::waktu::ke_date;

use super::repositori_santri_lama::{KolomLama, kolom_lama};

pub(super) async fn cari_sama(kunci: &KunciSantriLama) -> laravel::Result<Option<SantriLamaAda>> {
    let baris = match kunci.nomor_lama.as_deref() {
        Some(nomor) => cari_dengan_nomor(kunci, nomor).await?,
        None => cari_tanpa_nomor(kunci).await?,
    };
    baris.as_ref().map(baca_ada).transpose()
}

/// Memakai indeks `btrim(nomor_lama)`; hanya santri yang pernah dibuat oleh impor.
async fn cari_dengan_nomor(
    kunci: &KunciSantriLama,
    nomor: &str,
) -> laravel::Result<Option<AnyRow>> {
    let lahir = kunci.tanggal_lahir.as_ref().map(ke_date).transpose()?;
    let nama = kunci.nama.as_str();
    db::query!(
        "SELECT s.id::text AS id, d.kode_kabkota, s.nomor_santri IS NOT NULL AS bernomor,
                s.nik IS NOT NULL AS ber_nik
         FROM santri s JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE btrim(s.nomor_lama) = {nomor} AND s.nomor_lama IS NOT NULL
           AND s.deleted_at IS NULL AND s.tanggal_lahir IS NOT DISTINCT FROM {lahir}::date
           AND lower(regexp_replace(btrim(s.nama), '[[:space:]]+', ' ', 'g')) = {nama}
           AND EXISTS (SELECT 1 FROM impor_baris r WHERE r.santri_id = s.id)
         ORDER BY s.created_at LIMIT 1"
    )
    .select_one()
    .await
}

/// Memakai indeks `tanggal_lahir` bila tanggal lahirnya lengkap.
async fn cari_tanpa_nomor(kunci: &KunciSantriLama) -> laravel::Result<Option<AnyRow>> {
    let lahir = kunci.tanggal_lahir.as_ref().map(ke_date).transpose()?;
    let nama = kunci.nama.as_str();
    db::query!(
        "SELECT s.id::text AS id, d.kode_kabkota, s.nomor_santri IS NOT NULL AS bernomor,
                s.nik IS NOT NULL AS ber_nik
         FROM santri s JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.nomor_lama IS NULL AND s.deleted_at IS NULL
           AND ({lahir}::date IS NULL AND s.tanggal_lahir IS NULL OR s.tanggal_lahir = {lahir})
           AND lower(regexp_replace(btrim(s.nama), '[[:space:]]+', ' ', 'g')) = {nama}
           AND EXISTS (SELECT 1 FROM impor_baris r WHERE r.santri_id = s.id)
         ORDER BY s.created_at LIMIT 1"
    )
    .select_one()
    .await
}

fn baca_ada(baris: &AnyRow) -> laravel::Result<SantriLamaAda> {
    let kode: String = baris.try_get("kode_kabkota")?;
    Ok(SantriLamaAda {
        id: baris.try_get("id")?,
        kode_kabkota: KodeWilayah::dari(&kode)?,
        is_bernomor: baris.try_get("bernomor")?,
        is_ber_nik: baris.try_get("ber_nik")?,
    })
}

/// Kolom yang sudah terisi tidak berubah. Dipanggil di dalam transaksi pemanggil.
pub(super) async fn isi_yang_kosong(id: &str, s: &SantriLamaBaru) -> laravel::Result<()> {
    let k = kolom_lama(s)?;
    isi_identitas_kosong(id, &k).await?;
    isi_riwayat_kosong(id, s, &k).await
}

/// Status NIK ikut hanya bila NIK baru diisi, jenis identitas lama hanya bersama nomornya.
async fn isi_identitas_kosong(id: &str, k: &KolomLama<'_>) -> laravel::Result<()> {
    db::query!(
        "UPDATE santri SET nomor_santri = COALESCE(nomor_santri, {k.nomor}),
             nik = COALESCE(nik, {k.nik}),
             status_nik = CASE WHEN nik IS NULL THEN {k.status_nik} ELSE status_nik END,
             jenis_identitas_lama = CASE WHEN nomor_identitas_lama IS NULL
                 THEN {k.jenis_identitas} ELSE jenis_identitas_lama END,
             nomor_identitas_lama = COALESCE(nomor_identitas_lama, {k.nomor_identitas}),
             updated_at = now()
         WHERE id = {id}::uuid"
    )
    .update()
    .await
    .map(drop)
}

/// Tanda cek kedatangan ikut hanya bila jumlahnya baru diisi.
async fn isi_riwayat_kosong(
    id: &str,
    s: &SantriLamaBaru,
    k: &KolomLama<'_>,
) -> laravel::Result<()> {
    db::query!(
        "UPDATE santri SET tempat_lahir = COALESCE(tempat_lahir, {s.tempat_lahir}),
             tanggal_lahir = COALESCE(tanggal_lahir, {k.tanggal_lahir}),
             tanggal_masuk_pertama = COALESCE(tanggal_masuk_pertama, {k.masuk}),
             dpd_pendaftar_id = COALESCE(dpd_pendaftar_id, {s.dpd_pendaftar_id}::uuid),
             perlu_cek_kedatangan = CASE WHEN jumlah_kedatangan_sebelumnya IS NULL
                 THEN {s.perlu_cek_kedatangan} ELSE perlu_cek_kedatangan END,
             jumlah_kedatangan_sebelumnya = COALESCE(jumlah_kedatangan_sebelumnya, {k.jumlah})
         WHERE id = {id}::uuid"
    )
    .update()
    .await
    .map(drop)
}
