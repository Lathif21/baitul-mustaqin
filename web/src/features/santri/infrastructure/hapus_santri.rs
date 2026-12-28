//! Hapus data pribadi santri (D-101). Hanya Admin, jadi tanpa cakupan wilayah. Nomor santri,
//! jenis kelamin, kode wilayah domisili, persetujuan, dan riwayat kedatangan tetap; nama diganti
//! penanda agar riwayat tidak menampilkan identitas.

use std::time::SystemTime;

use laravel::db::{self, AnyRow};

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::{RepositoriHapusSantri, SantriUntukHapus};
use crate::waktu::ke_timestamp;

/// Pengganti nama santri yang datanya dihapus.
const NAMA_DIHAPUS: &str = "Data dihapus";

pub struct RepositoriHapusSantriDatabase;

impl RepositoriHapusSantri for RepositoriHapusSantriDatabase {
    async fn untuk_hapus(
        &self,
        id: &str,
        pada: SystemTime,
    ) -> Result<Option<SantriUntukHapus>, GalatPenyimpanan> {
        let baris = baris_santri(id, pada)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let santri = baris.as_ref().map(baca_santri).transpose();
        santri.map_err(GalatPenyimpanan::dari)
    }

    async fn hapus_data_pribadi(&self, id: &str) -> Result<(), GalatPenyimpanan> {
        hapus(id).await.map_err(GalatPenyimpanan::dari)
    }
}

/// Mengunci baris santri agar scan atau izin bersamaan menunggu sampai penghapusan selesai.
async fn baris_santri(id: &str, pada: SystemTime) -> laravel::Result<Option<AnyRow>> {
    let pada = ke_timestamp(pada)?;
    db::query!(
        "SELECT s.foto_path,
                EXISTS (SELECT 1 FROM izin i WHERE i.santri_id = s.id AND i.status = 'aktif'
                        AND i.kedaluwarsa_at > {pada}) AS izin_aktif,
                EXISTS (SELECT 1 FROM kedatangan k
                        WHERE k.santri_id = s.id AND k.waktu_keluar IS NULL) AS kedatangan_aktif,
                EXISTS (SELECT 1 FROM penitipan p JOIN kedatangan k ON k.id = p.kedatangan_id
                        WHERE k.santri_id = s.id AND p.diambil_at IS NULL) AS penitipan_aktif
         FROM santri s
         WHERE s.id = {id}::uuid AND s.deleted_at IS NULL
         FOR UPDATE OF s"
    )
    .select_one()
    .await
}

fn baca_santri(baris: &AnyRow) -> laravel::Result<SantriUntukHapus> {
    Ok(SantriUntukHapus {
        is_izin_aktif: baris.try_get("izin_aktif")?,
        is_kedatangan_aktif: baris.try_get("kedatangan_aktif")?,
        is_penitipan_aktif: baris.try_get("penitipan_aktif")?,
        foto_path: baris.try_get("foto_path")?,
    })
}

async fn hapus(id: &str) -> laravel::Result<()> {
    kosongkan_alamat(id).await?;
    db::query!(
        "UPDATE santri SET nama = {NAMA_DIHAPUS}, nik = NULL, status_nik = 'belum_diisi',
                tempat_lahir = NULL, tanggal_lahir = NULL, pekerjaan = NULL, no_hp = NULL,
                email = NULL, foto_path = NULL, nomor_lama = NULL, jenis_identitas_lama = NULL,
                nomor_identitas_lama = NULL, data_pribadi_dihapus_at = now(),
                deleted_at = now(), updated_at = now()
         WHERE id = {id}::uuid AND deleted_at IS NULL"
    )
    .update()
    .await
    .map(drop)
}

/// Kode wilayah tetap untuk statistik; alamat detail dan RT/RW di semua riwayat dikosongkan.
async fn kosongkan_alamat(id: &str) -> laravel::Result<()> {
    db::query!(
        "UPDATE domisili SET alamat_detail = NULL, rt = NULL, rw = NULL, updated_at = now()
         WHERE santri_id = {id}::uuid"
    )
    .update()
    .await
    .map(drop)
}
