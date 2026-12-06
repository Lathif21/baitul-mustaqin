use laravel::db;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    GagalSimpanSantri, HasilCari, KataKunciSantri, ProfilRingkas, RepositoriSantri, SantriBaru,
};
use crate::waktu::{ke_date, ke_timestamp};

use super::pencarian_santri;

pub struct RepositoriSantriDatabase;

impl RepositoriSantri for RepositoriSantriDatabase {
    async fn simpan(&self, santri: &SantriBaru) -> Result<String, GagalSimpanSantri> {
        let id = laravel::str::uuid7().to_string();
        let hasil = db::transaction(async |_| {
            sisipkan_santri(&id, santri).await?;
            sisipkan_domisili(&id, santri).await
        })
        .await;
        match hasil {
            Ok(()) => Ok(id),
            Err(galat) if db::is_unique_violation(&galat) => {
                Err(GagalSimpanSantri::NikSudahDipakai)
            }
            Err(galat) => Err(GalatPenyimpanan::dari(galat).into()),
        }
    }

    async fn cari(
        &self,
        kata: &KataKunciSantri,
        cakupan: &CakupanWilayah,
    ) -> Result<HasilCari, GalatPenyimpanan> {
        pencarian_santri::cari(kata, cakupan)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn ringkasan(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<ProfilRingkas>, GalatPenyimpanan> {
        pencarian_santri::ringkasan(id, cakupan)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn path_foto(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<String>, GalatPenyimpanan> {
        let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
        let path: Option<Option<String>> = db::query!(
            "SELECT s.foto_path FROM santri s
             JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
             WHERE s.id = {id}::uuid AND s.deleted_at IS NULL
               AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        Ok(path.flatten())
    }
}

/// Nilai kolom santri, disiapkan sebelum query agar query tetap pendek.
struct KolomSantri<'a> {
    nomor: &'a str,
    jenis_kelamin: &'static str,
    tanggal_lahir: Date,
    nik: &'a str,
    status_nik: &'static str,
    no_hp: &'a str,
    email: Option<&'a str>,
    jumlah: Option<i32>,
    dpd: Option<&'a str>,
    foto: &'a str,
    oleh: &'a str,
    persetujuan_at: Timestamp,
    sekarang: Timestamp,
}

fn kolom_santri(santri: &SantriBaru) -> laravel::Result<KolomSantri<'_>> {
    let kontak = &santri.data.kontak;
    let jumlah = santri.jumlah_kedatangan_sebelumnya.map(i32::try_from);
    Ok(KolomSantri {
        nomor: santri.nomor.nilai(),
        jenis_kelamin: santri.jenis_kelamin.kode(),
        tanggal_lahir: ke_date(&santri.tanggal_lahir)?,
        nik: santri.nik.nilai(),
        status_nik: santri.status_nik.kode(),
        no_hp: kontak.no_hp.nilai(),
        email: kontak.email.as_ref().map(|email| email.nilai()),
        jumlah: jumlah.transpose()?,
        dpd: santri.dpd_pendaftar_id.as_deref(),
        foto: &santri.foto_path,
        oleh: &santri.persetujuan.oleh,
        persetujuan_at: ke_timestamp(santri.persetujuan.waktu)?,
        sekarang: laravel::now().timestamp(),
    })
}

async fn sisipkan_santri(id: &str, santri: &SantriBaru) -> laravel::Result<()> {
    let k = kolom_santri(santri)?;
    let data = &santri.data;
    db::query!(
        "INSERT INTO santri (id, nomor_santri, nama, jenis_kelamin, tempat_lahir, tanggal_lahir,
                pekerjaan, nik, status_nik, no_hp, email, foto_path, dpd_pendaftar_id,
                jumlah_kedatangan_sebelumnya, persetujuan_at, persetujuan_oleh, created_at,
                updated_at)
         VALUES ({id}::uuid, {k.nomor}, {data.nama}, {k.jenis_kelamin}, {data.tempat_lahir},
                {k.tanggal_lahir}, {data.pekerjaan}, {k.nik}, {k.status_nik}, {k.no_hp},
                {k.email}, {k.foto}, {k.dpd}::uuid, {k.jumlah}, {k.persetujuan_at}, {k.oleh}::uuid,
                {k.sekarang}, {k.sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn sisipkan_domisili(santri_id: &str, santri: &SantriBaru) -> laravel::Result<()> {
    let id = laravel::str::uuid7().to_string();
    let (domisili, alamat) = (&santri.domisili, &santri.data.alamat);
    let (desa, kabkota) = (domisili.kode_desa.nilai(), domisili.kode_kabkota.nilai());
    let sejak = ke_date(&domisili.berlaku_sejak)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO domisili (id, santri_id, kode_desa, kode_kabkota, alamat_detail, rt, rw,
                berlaku_sejak, created_at, updated_at)
         VALUES ({id}::uuid, {santri_id}::uuid, {desa}, {kabkota}, {alamat.alamat_detail},
                {alamat.rt}, {alamat.rw}, {sejak}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}
