//! Pelengkapan NIK santri (NIK-03, OP-04, D-74), dibatasi cakupan (D-55).

use laravel::db::{self, AnyRow};
use laravel::time::civil::Date;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::nik::domain::StatusNik;
use crate::features::santri::domain::{
    GagalSimpanSantri, JenisKelamin, NikDilengkapi, RepositoriLengkapiNik, SantriUntukNik,
};
use crate::waktu::{ke_tanggal, ke_timestamp};

use super::calon_duplikat::catat_untuk;

pub struct RepositoriLengkapiNikDatabase;

impl RepositoriLengkapiNik for RepositoriLengkapiNikDatabase {
    async fn untuk_nik(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<SantriUntukNik>, GalatPenyimpanan> {
        let baris = baris_santri(santri_id, cakupan).await;
        let baris = baris.map_err(GalatPenyimpanan::dari)?;
        let santri = baris.as_ref().map(baca_santri).transpose();
        santri.map_err(GalatPenyimpanan::dari)
    }

    /// Dalam savepoint, agar NIK yang bentrok tidak membatalkan transaksi pemanggil. NIK baru
    /// bisa menjadi calon duplikat dengan identitas lama santri lain (D-72).
    async fn simpan_nik(&self, nik: &NikDilengkapi) -> Result<bool, GagalSimpanSantri> {
        let hasil = db::transaction(async |_| {
            let tersimpan = isi_nik(nik).await?;
            if tersimpan {
                catat_untuk(&nik.santri_id).await?;
            }
            Ok(tersimpan)
        })
        .await;
        match hasil {
            Ok(tersimpan) => Ok(tersimpan),
            Err(galat) if db::is_unique_violation(&galat) => {
                Err(GagalSimpanSantri::NikSudahDipakai)
            }
            Err(galat) => Err(GalatPenyimpanan::dari(galat).into()),
        }
    }
}

async fn baris_santri(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<Option<AnyRow>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    db::query!(
        "SELECT s.jenis_kelamin, s.tanggal_lahir, s.nik IS NOT NULL AS ber_nik,
                s.persetujuan_at IS NOT NULL AS ada_persetujuan
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE s.id = {id}::uuid AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select_one()
    .await
}

fn baca_santri(baris: &AnyRow) -> laravel::Result<SantriUntukNik> {
    let jenis_kelamin: String = baris.try_get("jenis_kelamin")?;
    let tanggal_lahir: Option<Date> = baris.try_get("tanggal_lahir")?;
    Ok(SantriUntukNik {
        jenis_kelamin: JenisKelamin::dari_kode(&jenis_kelamin)
            .ok_or_else(|| laravel::Error::msg("jenis kelamin santri tidak dikenal"))?,
        tanggal_lahir: tanggal_lahir.map(ke_tanggal).transpose()?,
        is_ber_nik: baris.try_get("ber_nik")?,
        is_ada_persetujuan: baris.try_get("ada_persetujuan")?,
    })
}

/// Hanya santri yang masih tanpa NIK; persetujuan yang sudah ada tidak ditimpa.
async fn isi_nik(n: &NikDilengkapi) -> laravel::Result<bool> {
    let (id, nik, status) = (&n.santri_id, n.nik.nilai(), StatusNik::ValidLokal.kode());
    let oleh = n.persetujuan.as_ref().map(|p| p.oleh.as_str());
    let pada = n
        .persetujuan
        .as_ref()
        .map(|p| ke_timestamp(p.waktu))
        .transpose()?;
    let jumlah = db::query!(
        "UPDATE santri SET nik = {nik}, status_nik = {status},
             persetujuan_at = COALESCE(persetujuan_at, {pada}),
             persetujuan_oleh = COALESCE(persetujuan_oleh, {oleh}::uuid), updated_at = now()
         WHERE id = {id}::uuid AND nik IS NULL AND deleted_at IS NULL"
    )
    .update()
    .await?;
    Ok(jumlah > 0)
}
