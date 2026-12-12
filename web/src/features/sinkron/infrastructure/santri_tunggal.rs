//! Satu santri yang di-scan saat online (OFF-03) dan fotonya (PRIV-06). Kolom santri sama dengan
//! tarik santri; izin, kedatangan, dan penitipan hanya yang aktif.

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::features::sinkron::domain::SantriTunggal;

pub(super) async fn santri_tunggal(
    id: &str,
    sekarang: Timestamp,
) -> laravel::Result<Option<SantriTunggal>> {
    let Some(santri) = santri(id).await? else {
        return Ok(None);
    };
    Ok(Some(SantriTunggal {
        santri,
        izin: daftar_json(&izin_aktif(id, sekarang).await?)?,
        kedatangan: daftar_json(&kedatangan_aktif(id).await?)?,
        penitipan: daftar_json(&penitipan_aktif(id).await?)?,
    }))
}

/// Path foto hanya bila santri punya izin aktif atau kedatangan aktif.
pub(super) async fn foto(id: &str, sekarang: Timestamp) -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT s.foto_path FROM santri s
         WHERE s.id = {id}::uuid AND s.deleted_at IS NULL AND s.foto_path IS NOT NULL
           AND (EXISTS (SELECT 1 FROM izin i WHERE i.santri_id = s.id AND i.status = 'aktif'
                        AND i.kedaluwarsa_at > {sekarang})
                OR EXISTS (SELECT 1 FROM kedatangan k
                           WHERE k.santri_id = s.id AND k.waktu_keluar IS NULL))"
    )
    .scalar()
    .await
}

async fn santri(id: &str) -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT json_build_object('id', t.id, 'nomor_santri', t.nomor_santri, 'nama', t.nama,
                    'jenis_kelamin', t.jenis_kelamin, 'tanggal_lahir', t.tanggal_lahir,
                    'status_nik', t.status_nik,
                    'jumlah_kedatangan_sebelumnya', t.jumlah_kedatangan_sebelumnya,
                    'jumlah_kedatangan_sistem',
                        (SELECT count(*) FROM kedatangan k WHERE k.santri_id = t.id),
                    'keluar_terakhir_at',
                        (SELECT max(k.waktu_keluar) FROM kedatangan k WHERE k.santri_id = t.id),
                    'dihapus', false)::text
         FROM santri t WHERE t.id = {id}::uuid AND t.deleted_at IS NULL"
    )
    .scalar()
    .await
}

async fn izin_aktif(id: &str, sekarang: Timestamp) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT json_build_object('id', t.id, 'santri_id', t.santri_id,
                    'diterbitkan_at', t.diterbitkan_at, 'kedaluwarsa_at', t.kedaluwarsa_at,
                    'status', t.status)::text AS data
         FROM izin t
         WHERE t.santri_id = {id}::uuid AND t.status = 'aktif' AND t.kedaluwarsa_at > {sekarang}"
    )
    .select()
    .await
}

async fn kedatangan_aktif(id: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT json_build_object('id', t.id, 'santri_id', t.santri_id, 'izin_id', t.izin_id,
                    'kamar_id', t.kamar_id, 'waktu_masuk', t.waktu_masuk,
                    'waktu_keluar', t.waktu_keluar)::text AS data
         FROM kedatangan t WHERE t.santri_id = {id}::uuid AND t.waktu_keluar IS NULL"
    )
    .select()
    .await
}

async fn penitipan_aktif(id: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT json_build_object('id', t.id, 'kedatangan_id', t.kedatangan_id,
                    'loker_id', t.loker_id, 'kode_tanda_terima', t.kode_tanda_terima,
                    'dititipkan_at', t.dititipkan_at, 'diambil_at', t.diambil_at,
                    'barang', COALESCE((
                        SELECT json_agg(json_build_object('id', b.id,
                                   'jenis_barang_id', b.jenis_barang_id, 'jumlah', b.jumlah,
                                   'keterangan', b.keterangan) ORDER BY b.created_at, b.id)
                        FROM barang_titipan b WHERE b.penitipan_id = t.id), '[]'::json)
                )::text AS data
         FROM penitipan t JOIN kedatangan k ON k.id = t.kedatangan_id
         WHERE k.santri_id = {id}::uuid AND t.diambil_at IS NULL"
    )
    .select()
    .await
}

fn daftar_json(baris: &[AnyRow]) -> laravel::Result<Vec<String>> {
    baris.iter().map(|satu| satu.try_get("data")).collect()
}
