//! Tarik master data: kamar, loker, jenis barang, dan alias jenis barang (D-77, D-78).

use laravel::db::{self, AnyRow};

use super::tarik::Batas;

pub(super) async fn kamar(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'nomor', t.nomor,
                    'jenis_kelamin', t.jenis_kelamin, 'aktif', t.aktif)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM kamar t
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}

pub(super) async fn loker(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'kode', t.kode,
                    'jenis_kelamin', t.jenis_kelamin)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM loker t
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}

pub(super) async fn jenis_barang(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'nama', t.nama)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM jenis_barang t
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}

/// ID buatan perangkat yang digabung ke jenis lain; pos mengganti ID lokalnya (TTP-01).
pub(super) async fn jenis_barang_alias(b: &Batas) -> laravel::Result<Vec<AnyRow>> {
    let (mikro, id, sebelum, batas) = (b.mikro, b.id.as_deref(), b.sebelum, b.batas);
    db::query!(
        "SELECT json_build_object('id', t.id, 'jenis_barang_id', t.jenis_barang_id)::text AS data,
                (extract(epoch FROM t.updated_at) * 1000000)::bigint AS mikro, t.id::text AS id
         FROM jenis_barang_alias t
         WHERE ({mikro}::bigint IS NULL OR (t.updated_at, t.id) >
                (timestamptz 'epoch' + {mikro}::bigint * interval '1 microsecond', {id}::uuid))
           AND t.updated_at < {sebelum}
         ORDER BY t.updated_at, t.id LIMIT {batas}"
    )
    .select()
    .await
}
