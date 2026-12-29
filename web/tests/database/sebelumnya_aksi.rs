//! Menyiapkan data `sebelumnya` dari contoh di `fixtures/aksi/` untuk aksi scan. Setiap contoh
//! mulai dari data kosong; kedatangan lama dicatat oleh Admin di perangkat tes.

use laravel::db;
use serde_json::Value;

/// Admin dan perangkat yang dipakai untuk baris yang butuh pencatat.
pub struct Pencatat<'a> {
    pub admin: &'a str,
    pub perangkat: &'a str,
}

pub async fn siapkan(sebelumnya: &Value, oleh: &Pencatat<'_>) -> laravel::Result<()> {
    kosongkan().await?;
    for satu in daftar(sebelumnya, "santri") {
        santri(&satu).await?;
    }
    for satu in daftar(sebelumnya, "izin") {
        izin(&satu, oleh.admin).await?;
    }
    master(sebelumnya).await?;
    for satu in daftar(sebelumnya, "kedatangan") {
        kedatangan(&satu, oleh).await?;
    }
    for satu in daftar(sebelumnya, "penitipan") {
        penitipan(&satu).await?;
    }
    Ok(())
}

fn daftar(sebelumnya: &Value, tabel: &str) -> Vec<Value> {
    sebelumnya[tabel].as_array().cloned().unwrap_or_default()
}

async fn kosongkan() -> laravel::Result<()> {
    db::query!(
        "TRUNCATE kejadian_penitipan, koreksi_kedatangan, barang_titipan, penitipan, kedatangan,
                  izin, domisili, kamar, loker,
                  jenis_barang_alias, jenis_barang"
    )
    .update()
    .await?;
    db::query!("DELETE FROM santri").delete().await?;
    Ok(())
}

async fn master(sebelumnya: &Value) -> laravel::Result<()> {
    for satu in daftar(sebelumnya, "kamar") {
        kamar(&satu).await?;
    }
    for satu in daftar(sebelumnya, "loker") {
        loker(&satu).await?;
    }
    for satu in daftar(sebelumnya, "jenis_barang") {
        jenis_barang(&satu).await?;
    }
    for satu in daftar(sebelumnya, "jenis_barang_alias") {
        jenis_barang_alias(&satu).await?;
    }
    Ok(())
}

/// Santri sintetis berdomisili di 3507; NIK valid diisi NIK buatan.
async fn santri(satu: &Value) -> laravel::Result<()> {
    let (id, jenis_kelamin) = (satu["id"].as_str(), satu["jenis_kelamin"].as_str());
    let nik = satu["nik_valid"]
        .as_bool()
        .unwrap_or_default()
        .then_some("3507014101000001");
    db::query!(
        "INSERT INTO santri (id, nama, jenis_kelamin, nik, status_nik, created_at, updated_at)
         VALUES ({id}::uuid, 'Santri Uji', {jenis_kelamin}, {nik},
                 CASE WHEN {nik}::text IS NULL THEN 'belum_diisi' ELSE 'valid_lokal' END,
                 now() - interval '1 hour', now() - interval '1 hour')"
    )
    .insert()
    .await?;
    domisili(id).await
}

async fn domisili(santri_id: Option<&str>) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO domisili (id, santri_id, kode_kabkota, berlaku_sejak, created_at, updated_at)
         VALUES (uuidv7(), {santri_id}::uuid, '3507', '2026-01-01', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn izin(satu: &Value, admin: &str) -> laravel::Result<()> {
    let (id, santri_id) = (satu["id"].as_str(), satu["santri_id"].as_str());
    let (kedaluwarsa, status) = (satu["kedaluwarsa_at"].as_str(), satu["status"].as_str());
    db::query!(
        "INSERT INTO izin (id, santri_id, dpd_id, diterbitkan_oleh, diterbitkan_at, kedaluwarsa_at,
                           status, created_at, updated_at)
         VALUES ({id}::uuid, {santri_id}::uuid, (SELECT id FROM dpd WHERE kode_kabkota = '3507'),
                 {admin}::uuid, {kedaluwarsa}::timestamptz - interval '30 days',
                 {kedaluwarsa}::timestamptz, {status}, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn kamar(satu: &Value) -> laravel::Result<()> {
    let (id, nomor) = (satu["id"].as_str(), satu["nomor"].as_str());
    let (jenis_kelamin, aktif) = (satu["jenis_kelamin"].as_str(), satu["aktif"].as_bool());
    db::query!(
        "INSERT INTO kamar (id, nomor, jenis_kelamin, aktif, created_at, updated_at)
         VALUES ({id}::uuid, {nomor}, {jenis_kelamin}, {aktif}, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn loker(satu: &Value) -> laravel::Result<()> {
    let (id, kode, jenis_kelamin) = (
        satu["id"].as_str(),
        satu["kode"].as_str(),
        satu["jenis_kelamin"].as_str(),
    );
    db::query!(
        "INSERT INTO loker (id, kode, jenis_kelamin, created_at, updated_at)
         VALUES ({id}::uuid, {kode}, {jenis_kelamin}, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn jenis_barang(satu: &Value) -> laravel::Result<()> {
    let (id, nama) = (satu["id"].as_str(), satu["nama"].as_str());
    db::query!(
        "INSERT INTO jenis_barang (id, nama, created_at, updated_at)
         VALUES ({id}::uuid, {nama}, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn jenis_barang_alias(satu: &Value) -> laravel::Result<()> {
    let (id, jenis_barang_id) = (satu["id"].as_str(), satu["jenis_barang_id"].as_str());
    db::query!(
        "INSERT INTO jenis_barang_alias (id, jenis_barang_id, created_at, updated_at)
         VALUES ({id}::uuid, {jenis_barang_id}::uuid, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn kedatangan(satu: &Value, oleh: &Pencatat<'_>) -> laravel::Result<()> {
    let kolom = |nama: &str| satu[nama].as_str();
    let (id, santri_id, izin_id) = (kolom("id"), kolom("santri_id"), kolom("izin_id"));
    let (kamar_id, masuk) = (kolom("kamar_id"), kolom("waktu_masuk"));
    let keluar = kolom("waktu_keluar");
    let (admin, perangkat) = (oleh.admin, oleh.perangkat);
    db::query!(
        "INSERT INTO kedatangan (id, santri_id, izin_id, kamar_id, domisili_id, waktu_masuk,
                                 waktu_keluar, dicatat_masuk_oleh, dicatat_keluar_oleh,
                                 perangkat_id, created_at, updated_at)
         SELECT {id}::uuid, {santri_id}::uuid, {izin_id}::uuid, {kamar_id}::uuid, d.id,
                {masuk}::timestamptz, {keluar}::timestamptz, {admin}::uuid,
                CASE WHEN {keluar}::text IS NULL THEN NULL ELSE {admin}::uuid END,
                {perangkat}::uuid, now(), now()
         FROM domisili d WHERE d.santri_id = {santri_id}::uuid"
    )
    .insert()
    .await?;
    Ok(())
}

async fn penitipan(satu: &Value) -> laravel::Result<()> {
    let kolom = |nama: &str| satu[nama].as_str();
    let (id, kedatangan_id, loker_id) = (kolom("id"), kolom("kedatangan_id"), kolom("loker_id"));
    let (kode, dititipkan) = (kolom("kode_tanda_terima"), kolom("dititipkan_at"));
    let (diambil, cara) = (kolom("diambil_at"), kolom("cara_ambil"));
    db::query!(
        "INSERT INTO penitipan (id, kedatangan_id, loker_id, kode_tanda_terima, dititipkan_at,
                                diambil_at, cara_ambil, created_at, updated_at)
         VALUES ({id}::uuid, {kedatangan_id}::uuid, {loker_id}::uuid, {kode},
                 {dititipkan}::timestamptz, {diambil}::timestamptz, {cara}, now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}
