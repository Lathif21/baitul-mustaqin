//! Aksi perangkat di PostgreSQL (OFF-02). `hasil` menyimpan balasan untuk perangkat agar kiriman
//! ulang dengan ID yang sama mendapat jawaban yang sama.

use laravel::db;
use serde_json::json;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::sinkron::domain::{
    AksiPerangkat, HasilAksi, PemeriksaPengguna, Penolakan, RepositoriAksi,
};
use crate::waktu::ke_timestamp;

pub struct RepositoriAksiDatabase;

impl RepositoriAksi for RepositoriAksiDatabase {
    async fn hasil_tersimpan(&self, id: &str) -> Result<Option<HasilAksi>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT status, alasan_tolak, hasil->>'jenis_barang_id' AS jenis_barang_id
             FROM aksi_perangkat WHERE id = {id}::uuid"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris.as_ref().map(baca_hasil).transpose()
    }

    async fn simpan(
        &self,
        aksi: &AksiPerangkat,
        hasil: &HasilAksi,
    ) -> Result<(), GalatPenyimpanan> {
        sisipkan(aksi, hasil).await.map_err(GalatPenyimpanan::dari)
    }
}

/// Pengguna yang tidak dikenal disimpan tanpa `pengguna_id` agar penolakannya tetap tercatat.
async fn sisipkan(aksi: &AksiPerangkat, hasil: &HasilAksi) -> laravel::Result<()> {
    let (id, perangkat_id, pengguna_id) = (&aksi.id, &aksi.perangkat_id, &aksi.pengguna_id);
    let (jenis, isi_mentah) = (&aksi.jenis, &aksi.isi_mentah);
    let terjadi_at = ke_timestamp(aksi.terjadi_at)?;
    let (status, alasan, hasil) = kolom_hasil(hasil);
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO aksi_perangkat (id, perangkat_id, pengguna_id, jenis, isi, terjadi_at,
                                     status, alasan_tolak, hasil, created_at, updated_at)
         VALUES ({id}::uuid, {perangkat_id}::uuid,
                 (SELECT p.id FROM pengguna p WHERE p.id = {pengguna_id}::uuid),
                 {jenis}, {isi_mentah}::jsonb, {terjadi_at}, {status}, {alasan},
                 {hasil}::jsonb, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

fn kolom_hasil(hasil: &HasilAksi) -> (&'static str, Option<&'static str>, Option<String>) {
    match hasil {
        HasilAksi::Diterima { jenis_barang_id } => {
            let isi = jenis_barang_id
                .as_ref()
                .map(|id| json!({ "jenis_barang_id": id }).to_string());
            ("diterima", None, isi)
        }
        HasilAksi::Ditolak(penolakan) => ("ditolak", Some(penolakan.kode()), None),
    }
}

fn baca_hasil(baris: &db::AnyRow) -> Result<HasilAksi, GalatPenyimpanan> {
    let baca = || -> laravel::Result<HasilAksi> {
        let status: String = baris.try_get("status")?;
        if status == "diterima" {
            let jenis_barang_id = baris.try_get("jenis_barang_id")?;
            return Ok(HasilAksi::Diterima { jenis_barang_id });
        }
        let kode: Option<String> = baris.try_get("alasan_tolak")?;
        let penolakan = kode.as_deref().and_then(Penolakan::dari_kode);
        let penolakan = penolakan.ok_or_else(|| laravel::Error::msg("alasan tolak tak dikenal"))?;
        Ok(HasilAksi::Ditolak(penolakan))
    };
    baca().map_err(GalatPenyimpanan::dari)
}

pub struct PemeriksaPenggunaDatabase;

impl PemeriksaPengguna for PemeriksaPenggunaDatabase {
    async fn is_admin_aktif(&self, pengguna_id: &str) -> Result<bool, GalatPenyimpanan> {
        let ada: Option<bool> = db::query!(
            "SELECT EXISTS (SELECT 1 FROM pengguna
                            WHERE id = {pengguna_id}::uuid AND role = 'admin' AND aktif)"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        Ok(ada.unwrap_or_default())
    }
}
