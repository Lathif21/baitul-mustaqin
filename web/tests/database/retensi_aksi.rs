//! D-84: aksi perangkat pos disimpan 6 bulan seperti log aktivitas. Aksi yang masih perlu ditinjau
//! tidak dihapus; aksi yang sudah ditinjau dihitung sejak ditinjau.

use laravel::db;
use laravel::testing::prelude::*;

use crate::bantuan::buat_admin;
use crate::perangkat::daftarkan as daftarkan_perangkat;

/// Status, umur sejak diterima server, umur sejak ditinjau (bila ditinjau), dan apakah aksinya
/// harus tetap ada.
type Contoh = (&'static str, &'static str, Option<&'static str>, bool);

const CONTOH: [Contoh; 5] = [
    ("diterima", "6 months 1 day", None, false),
    ("diterima", "5 months 28 days", None, true),
    ("ditolak", "1 year", None, true),
    ("ditinjau", "1 year", Some("6 months 1 day"), false),
    ("ditinjau", "1 year", Some("5 months 28 days"), true),
];

async fn sisipkan_aksi(siap: &(String, String), contoh: Contoh) -> laravel::Result<String> {
    let (perangkat, admin) = siap;
    let id = laravel::str::uuid7().to_string();
    let (status, umur, ditinjau, _) = contoh;
    db::query!(
        "INSERT INTO aksi_perangkat (id, perangkat_id, pengguna_id, jenis, isi, terjadi_at,
            status, alasan_tolak, ditinjau_oleh, ditinjau_at, catatan_tinjau,
            created_at, updated_at)
         VALUES ({id}::uuid, {perangkat}::uuid, {admin}::uuid, 'scan_masuk', jsonb_build_object(),
            now() - {umur}::interval, {status},
            CASE WHEN {status} = 'diterima' THEN NULL ELSE 'tanpa_izin' END,
            CASE WHEN {ditinjau}::text IS NULL THEN NULL ELSE {admin}::uuid END,
            now() - {ditinjau}::interval,
            CASE WHEN {ditinjau}::text IS NULL THEN NULL ELSE 'Sudah dicek' END,
            now() - {umur}::interval, now() - {umur}::interval)"
    )
    .insert()
    .await?;
    Ok(id)
}

/// Contoh aksi berbagai umur; mengembalikan ID aksi yang harus tetap ada.
async fn sisipkan_contoh(siap: &(String, String)) -> laravel::Result<Vec<String>> {
    let mut tersisa = Vec::new();
    for contoh in CONTOH {
        let id = sisipkan_aksi(siap, contoh).await?;
        if contoh.3 {
            tersisa.push(id);
        }
    }
    Ok(tersisa)
}

/// ID aksi yang tersisa, urut, dipisah koma.
async fn aksi_tersisa() -> laravel::Result<Option<String>> {
    db::query!("SELECT string_agg(id::text, ',' ORDER BY id) FROM aksi_perangkat")
        .scalar()
        .await
}

#[laravel::test]
async fn d_84_menghapus_aksi_lebih_dari_6_bulan_kecuali_yang_perlu_ditinjau(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin.retensi").await?;
    let perangkat = daftarkan_perangkat(&app, &admin).await?.id;
    let mut tersisa = sisipkan_contoh(&(perangkat, admin.id.to_string())).await?;

    app::console::sinkron::hapus_aksi_kedaluwarsa().await?;
    app::console::sinkron::hapus_aksi_kedaluwarsa().await?;

    tersisa.sort();
    assert_eq!(aksi_tersisa().await?, Some(tersisa.join(",")));
    Ok(())
}
