use std::time::SystemTime;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

use super::domain::{
    BarisLog, EntriLog, FilterLog, HalamanLog, PencatatAktivitas, RepositoriLog,
    UKURAN_HALAMAN_LOG, UMUR_LOG_BULAN,
};

#[derive(Clone, Copy)]
pub struct RepositoriLogDatabase;

impl PencatatAktivitas for RepositoriLogDatabase {
    async fn catat(&self, entri: &EntriLog) -> Result<(), GalatPenyimpanan> {
        sisipkan(entri).await.map_err(GalatPenyimpanan::dari)
    }
}

/// Nilai kolom satu entri log, disiapkan sebelum query agar query tetap pendek.
struct KolomLog<'a> {
    id: String,
    waktu: Timestamp,
    pengguna: Option<&'a str>,
    aksi: &'static str,
    entitas: Option<&'static str>,
    entitas_id: Option<&'a str>,
    alasan: Option<&'a str>,
    sumber: &'static str,
    perangkat: Option<&'a str>,
    diterima: Timestamp,
}

fn kolom_log(entri: &EntriLog) -> laravel::Result<KolomLog<'_>> {
    let konteks = &entri.konteks;
    Ok(KolomLog {
        id: laravel::str::uuid7().to_string(),
        waktu: ke_timestamp(konteks.waktu)?,
        pengguna: konteks.pengguna_id.as_deref(),
        aksi: entri.aksi.kode(),
        entitas: entri.entitas.as_ref().map(|entitas| entitas.jenis),
        entitas_id: entri.entitas.as_ref().map(|entitas| entitas.id.as_str()),
        alasan: entri.alasan.as_deref(),
        sumber: konteks.sumber.kode(),
        perangkat: konteks.perangkat_id.as_deref(),
        diterima: laravel::now().timestamp(),
    })
}

async fn sisipkan(entri: &EntriLog) -> laravel::Result<()> {
    let k = kolom_log(entri)?;
    db::query!(
        "INSERT INTO log_aktivitas (id, waktu, pengguna_id, aksi, entitas, entitas_id, alasan,
                sumber, perangkat_id, created_at)
         VALUES ({k.id}::uuid, {k.waktu}, {k.pengguna}::uuid, {k.aksi}, {k.entitas},
                {k.entitas_id}::uuid, {k.alasan}, {k.sumber}, {k.perangkat}::uuid, {k.diterima})"
    )
    .insert()
    .await?;
    Ok(())
}

impl RepositoriLog for RepositoriLogDatabase {
    async fn daftar(
        &self,
        filter: &FilterLog,
        halaman: u32,
    ) -> Result<HalamanLog, GalatPenyimpanan> {
        let mut baris = pilih(filter, halaman)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let ada_berikutnya = baris.len() > UKURAN_HALAMAN_LOG as usize;
        baris.truncate(UKURAN_HALAMAN_LOG as usize);
        Ok(HalamanLog {
            baris,
            ada_berikutnya,
        })
    }

    async fn hapus_yang_kedaluwarsa(&self, sekarang: SystemTime) -> Result<u64, GalatPenyimpanan> {
        let sekarang = ke_timestamp(sekarang).map_err(GalatPenyimpanan::dari)?;
        let bulan = i32::try_from(UMUR_LOG_BULAN).unwrap_or(i32::MAX);
        db::query!(
            "DELETE FROM log_aktivitas
             WHERE waktu < {sekarang}::timestamptz - make_interval(months => {bulan})"
        )
        .delete()
        .await
        .map_err(GalatPenyimpanan::dari)
    }
}

struct ParameterFilter<'a> {
    pengguna: Option<&'a str>,
    aksi: Option<&'static str>,
    mulai: Option<Timestamp>,
    sebelum: Option<Timestamp>,
    batas: i64,
    lewati: i64,
}

/// Satu baris lebih dari ukuran halaman diambil untuk tahu apakah ada halaman berikutnya.
fn parameter_filter(filter: &FilterLog, halaman: u32) -> laravel::Result<ParameterFilter<'_>> {
    Ok(ParameterFilter {
        pengguna: filter.pengguna_id.as_deref(),
        aksi: filter.aksi.map(|aksi| aksi.kode()),
        mulai: filter.mulai.map(ke_timestamp).transpose()?,
        sebelum: filter.sebelum.map(ke_timestamp).transpose()?,
        batas: i64::from(UKURAN_HALAMAN_LOG) + 1,
        lewati: i64::from(halaman.saturating_sub(1)) * i64::from(UKURAN_HALAMAN_LOG),
    })
}

async fn pilih(filter: &FilterLog, halaman: u32) -> laravel::Result<Vec<BarisLog>> {
    let p = parameter_filter(filter, halaman)?;
    let baris = db::query!(
        "SELECT l.waktu, pp.username AS username_pelaku, l.aksi, l.entitas,
                pe.username AS username_entitas, l.alasan, l.sumber
         FROM log_aktivitas l LEFT JOIN pengguna pp ON pp.id = l.pengguna_id
         LEFT JOIN pengguna pe ON l.entitas = 'pengguna' AND pe.id = l.entitas_id
         WHERE ({p.pengguna}::uuid IS NULL OR {p.pengguna}::uuid IN (l.pengguna_id, pe.id))
           AND ({p.aksi}::text IS NULL OR l.aksi = {p.aksi})
           AND ({p.mulai}::timestamptz IS NULL OR l.waktu >= {p.mulai})
           AND ({p.sebelum}::timestamptz IS NULL OR l.waktu < {p.sebelum})
         ORDER BY l.waktu DESC, l.id DESC LIMIT {p.batas} OFFSET {p.lewati}"
    )
    .select()
    .await?;
    baris.iter().map(baca_baris).collect()
}

fn baca_baris(baris: &AnyRow) -> laravel::Result<BarisLog> {
    let waktu: Timestamp = baris.try_get("waktu")?;
    Ok(BarisLog {
        waktu: ke_waktu_sistem(waktu),
        username_pelaku: baris.try_get("username_pelaku")?,
        aksi: baris.try_get("aksi")?,
        entitas: baris.try_get("entitas")?,
        username_entitas: baris.try_get("username_entitas")?,
        alasan: baris.try_get("alasan")?,
        sumber: baris.try_get("sumber")?,
    })
}
