//! Penyimpanan santri data lama (IMP-04 s.d. IMP-06, D-70): santri tanpa persetujuan (OP-04)
//! dan domisili kab/kota tanpa desa.

use laravel::db;
use laravel::time::civil::Date;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::nik::domain::StatusNik;
use crate::features::santri::domain::{
    DomisiliLama, GagalSimpanSantri, RepositoriSantriLama, SantriLamaBaru,
};
use crate::waktu::ke_date;

pub struct RepositoriSantriLamaDatabase;

impl RepositoriSantriLama for RepositoriSantriLamaDatabase {
    async fn simpan_lama(&self, santri: &SantriLamaBaru) -> Result<String, GagalSimpanSantri> {
        let id = laravel::str::uuid7().to_string();
        let hasil = db::transaction(async |_| {
            sisipkan_santri(&id, santri).await?;
            sisipkan_domisili(&id, &santri.domisili).await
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
}

/// Nilai kolom yang perlu diubah bentuknya, disiapkan sebelum query agar query tetap pendek.
struct KolomLama<'a> {
    nomor: Option<&'a str>,
    jenis_kelamin: &'static str,
    tanggal_lahir: Option<Date>,
    nik: Option<&'a str>,
    status_nik: &'static str,
    jenis_identitas: Option<&'a str>,
    nomor_identitas: Option<&'a str>,
    masuk: Option<Date>,
    jumlah: Option<i32>,
}

fn kolom_lama(santri: &SantriLamaBaru) -> laravel::Result<KolomLama<'_>> {
    let status_nik = match santri.nik {
        Some(_) => StatusNik::ValidLokal,
        None => StatusNik::BelumDiisi,
    };
    let identitas = santri.identitas_lama.as_ref();
    let jumlah = santri.jumlah_kedatangan_sebelumnya.map(i32::try_from);
    Ok(KolomLama {
        nomor: santri.nomor.as_ref().map(|nomor| nomor.nilai()),
        jenis_kelamin: santri.jenis_kelamin.kode(),
        tanggal_lahir: tanggal_opsional(santri.tanggal_lahir.as_ref())?,
        nik: santri.nik.as_ref().map(|nik| nik.nilai()),
        status_nik: status_nik.kode(),
        jenis_identitas: identitas.and_then(|identitas| identitas.jenis.as_deref()),
        nomor_identitas: identitas.map(|identitas| identitas.nomor.as_str()),
        masuk: tanggal_opsional(santri.tanggal_masuk_pertama.as_ref())?,
        jumlah: jumlah.transpose()?,
    })
}

fn tanggal_opsional(tanggal: Option<&Tanggal>) -> laravel::Result<Option<Date>> {
    tanggal.map(ke_date).transpose()
}

async fn sisipkan_santri(id: &str, s: &SantriLamaBaru) -> laravel::Result<()> {
    let k = kolom_lama(s)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO santri (id, nomor_santri, nama, jenis_kelamin, tempat_lahir, tanggal_lahir,
                nik, status_nik, tanggal_masuk_pertama, dpd_pendaftar_id,
                jumlah_kedatangan_sebelumnya, perlu_cek_kedatangan, nomor_lama,
                jenis_identitas_lama, nomor_identitas_lama, created_at, updated_at)
         VALUES ({id}::uuid, {k.nomor}, {s.nama}, {k.jenis_kelamin}, {s.tempat_lahir},
                {k.tanggal_lahir}, {k.nik}, {k.status_nik}, {k.masuk},
                {s.dpd_pendaftar_id}::uuid, {k.jumlah}, {s.perlu_cek_kedatangan}, {s.nomor_lama},
                {k.jenis_identitas}, {k.nomor_identitas}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn sisipkan_domisili(santri_id: &str, domisili: &DomisiliLama) -> laravel::Result<()> {
    let id = laravel::str::uuid7().to_string();
    let kabkota = domisili.kode_kabkota.nilai();
    let sejak = ke_date(&domisili.berlaku_sejak)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "INSERT INTO domisili (id, santri_id, kode_kabkota, berlaku_sejak, created_at, updated_at)
         VALUES ({id}::uuid, {santri_id}::uuid, {kabkota}, {sejak}, {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}
