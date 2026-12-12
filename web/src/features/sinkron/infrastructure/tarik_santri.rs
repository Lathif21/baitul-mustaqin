//! Tarik santri ringkas, izin, kedatangan, dan penitipan (OFF-01). Santri hanya membawa kolom
//! ringkas di `03-data-model.md`; santri yang dihapus atau digabung dikirim dengan `dihapus`
//! agar pos membuangnya.

use laravel::db::{self, AnyRow};

use super::tarik::Batas;

pub(super) async fn santri(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'nomor_santri', t.nomor_santri, 'nama', t.nama,
                    'jenis_kelamin', t.jenis_kelamin, 'tanggal_lahir', t.tanggal_lahir,
                    'status_nik', t.status_nik, 'dihapus', t.deleted_at IS NOT NULL,
                    'jumlah_kedatangan_sebelumnya', t.jumlah_kedatangan_sebelumnya,
                    'jumlah_kedatangan_sistem', k.jumlah,
                    'keluar_terakhir_at', k.keluar)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM santri t, LATERAL (SELECT count(*) AS jumlah, max(waktu_keluar) AS keluar
                                 FROM kedatangan WHERE santri_id = t.id) k
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}

/// Semua izin yang berubah; pos menyimpan hanya yang aktif dan belum kedaluwarsa.
pub(super) async fn izin(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'santri_id', t.santri_id,
                    'diterbitkan_at', t.diterbitkan_at, 'kedaluwarsa_at', t.kedaluwarsa_at,
                    'status', t.status)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM izin t
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}

/// Semua kedatangan yang berubah; pos menyimpan hanya yang belum keluar.
pub(super) async fn kedatangan(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'santri_id', t.santri_id, 'izin_id', t.izin_id,
                    'kamar_id', t.kamar_id, 'waktu_masuk', t.waktu_masuk,
                    'waktu_keluar', t.waktu_keluar)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM kedatangan t
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}

/// Penitipan beserta barangnya; pos menyimpan hanya yang belum diambil.
pub(super) async fn penitipan(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'kedatangan_id', t.kedatangan_id,
                    'loker_id', t.loker_id, 'kode_tanda_terima', t.kode_tanda_terima,
                    'dititipkan_at', t.dititipkan_at, 'diambil_at', t.diambil_at,
                    'barang', b.barang)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM penitipan t, LATERAL (SELECT COALESCE(json_agg(json_build_object('id', id,
                    'jenis_barang_id', jenis_barang_id, 'jumlah', jumlah, 'keterangan', keterangan)
                    ORDER BY created_at, id), '[]') AS barang
                FROM barang_titipan WHERE penitipan_id = t.id) b
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}
