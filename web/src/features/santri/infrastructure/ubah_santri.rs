//! Ubah data santri oleh Admin (D-100). Hanya Admin, jadi tanpa cakupan wilayah; santri yang
//! dihapus lunak tidak ditemukan.

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::nik::domain::Nik;
use crate::features::santri::domain::{
    JenisKelamin, RepositoriUbahSantri, SantriUntukUbah, UbahanSantri,
};
use crate::waktu::ke_date;

use super::calon_duplikat::catat_untuk;

pub struct RepositoriUbahSantriDatabase;

impl RepositoriUbahSantri for RepositoriUbahSantriDatabase {
    async fn untuk_ubah(&self, id: &str) -> Result<Option<SantriUntukUbah>, GalatPenyimpanan> {
        let baris = baris_santri(id).await.map_err(GalatPenyimpanan::dari)?;
        let santri = baris.as_ref().map(baca_santri).transpose();
        santri.map_err(GalatPenyimpanan::dari)
    }

    async fn simpan_ubahan(&self, ubahan: &UbahanSantri) -> Result<(), GalatPenyimpanan> {
        simpan(ubahan).await.map_err(GalatPenyimpanan::dari)
    }
}

async fn baris_santri(id: &str) -> laravel::Result<Option<AnyRow>> {
    db::query!(
        "SELECT s.jenis_kelamin, s.nik, s.foto_path,
                EXISTS (SELECT 1 FROM kedatangan k
                        WHERE k.santri_id = s.id AND k.waktu_keluar IS NULL) AS kedatangan_aktif
         FROM santri s
         WHERE s.id = {id}::uuid AND s.deleted_at IS NULL"
    )
    .select_one()
    .await
}

fn baca_santri(baris: &AnyRow) -> laravel::Result<SantriUntukUbah> {
    let jenis_kelamin: String = baris.try_get("jenis_kelamin")?;
    let nik: Option<String> = baris.try_get("nik")?;
    Ok(SantriUntukUbah {
        jenis_kelamin: JenisKelamin::dari_kode(&jenis_kelamin)
            .ok_or_else(|| laravel::Error::msg("jenis kelamin santri tidak dikenal"))?,
        nik: nik.as_deref().map(Nik::dari).transpose()?,
        is_kedatangan_aktif: baris.try_get("kedatangan_aktif")?,
        foto_path: baris.try_get("foto_path")?,
    })
}

/// Foto lama tetap bila tidak diganti. Nama atau tanggal lahir baru bisa membuka calon duplikat.
async fn simpan(u: &UbahanSantri) -> laravel::Result<()> {
    let (id, data, kontak) = (&u.santri_id, &u.data, &u.data.kontak);
    let (jenis_kelamin, tanggal_lahir) = (u.jenis_kelamin.kode(), ke_date(&u.tanggal_lahir)?);
    let (no_hp, email) = (
        kontak.no_hp.nilai(),
        kontak.email.as_ref().map(|e| e.nilai()),
    );
    db::query!(
        "UPDATE santri SET nama = {data.nama}, jenis_kelamin = {jenis_kelamin},
                tempat_lahir = {data.tempat_lahir}, tanggal_lahir = {tanggal_lahir},
                pekerjaan = {data.pekerjaan}, no_hp = {no_hp}, email = {email},
                foto_path = coalesce({u.foto_path}, foto_path), updated_at = now()
         WHERE id = {id}::uuid AND deleted_at IS NULL"
    )
    .update()
    .await?;
    catat_untuk(id).await
}
