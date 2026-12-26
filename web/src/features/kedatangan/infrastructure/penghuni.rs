//! Riwayat penghuni kamar (KMR-02, D-87): kedatangan yang beririsan dengan rentang, memakai
//! indeks `(kamar_id, waktu_masuk)`. Santri yang dihapus tidak ikut.

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::{PenghuniKamar, RentangWaktu, RepositoriPenghuniKamar};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

#[derive(Clone, Copy)]
pub struct RepositoriPenghuniKamarDatabase;

impl RepositoriPenghuniKamar for RepositoriPenghuniKamarDatabase {
    async fn penghuni(
        &self,
        kamar_id: &str,
        rentang: &RentangWaktu,
    ) -> Result<Vec<PenghuniKamar>, GalatPenyimpanan> {
        penghuni(kamar_id, rentang)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn penghuni(kamar_id: &str, rentang: &RentangWaktu) -> laravel::Result<Vec<PenghuniKamar>> {
    let (awal, akhir) = (ke_timestamp(rentang.awal)?, ke_timestamp(rentang.akhir)?);
    let baris = db::query!(
        "SELECT k.id::text AS kedatangan_id, s.id::text AS santri_id, s.nomor_santri, s.nama,
                w.nama AS nama_kabkota, k.waktu_masuk, k.waktu_keluar
         FROM kedatangan k
         JOIN santri s ON s.id = k.santri_id AND s.deleted_at IS NULL
         JOIN domisili d ON d.id = k.domisili_id
         JOIN wilayah w ON w.kode = d.kode_kabkota
         WHERE k.kamar_id = {kamar_id}::uuid AND k.waktu_masuk < {akhir}
           AND (k.waktu_keluar IS NULL OR k.waktu_keluar > {awal})
         ORDER BY k.waktu_masuk, k.id"
    )
    .select()
    .await?;
    baris.iter().map(baca_penghuni).collect()
}

fn baca_penghuni(baris: &AnyRow) -> laravel::Result<PenghuniKamar> {
    let keluar: Option<Timestamp> = baris.try_get("waktu_keluar")?;
    Ok(PenghuniKamar {
        kedatangan_id: baris.try_get("kedatangan_id")?,
        santri_id: baris.try_get("santri_id")?,
        nomor_santri: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        nama_kabkota: baris.try_get("nama_kabkota")?,
        waktu_masuk: ke_waktu_sistem(baris.try_get("waktu_masuk")?),
        waktu_keluar: keluar.map(ke_waktu_sistem),
    })
}
