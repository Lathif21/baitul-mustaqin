//! Loker dan penitipan Laporan Penitipan (LAP-03). Barang dan kejadian dibaca per rentang lalu
//! dipasangkan dengan penitipannya.

use std::collections::HashMap;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::RentangWaktu;
use crate::features::laporan::domain::{
    BarangLaporan, BarisLoker, KejadianLaporan, PemakaiLoker, PenitipanLaporan,
    RepositoriLaporanPenitipan,
};
use crate::features::penitipan::domain::{CaraAmbil, JenisKejadian};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

use super::baca::{jenis_kelamin, waktu_opsional};

#[derive(Clone, Copy)]
pub struct RepositoriLaporanPenitipanDatabase;

impl RepositoriLaporanPenitipan for RepositoriLaporanPenitipanDatabase {
    async fn loker(&self) -> Result<Vec<BarisLoker>, GalatPenyimpanan> {
        loker().await.map_err(GalatPenyimpanan::dari)
    }

    async fn penitipan(
        &self,
        rentang: &RentangWaktu,
    ) -> Result<Vec<PenitipanLaporan>, GalatPenyimpanan> {
        penitipan(rentang).await.map_err(GalatPenyimpanan::dari)
    }
}

async fn loker() -> laravel::Result<Vec<BarisLoker>> {
    let baris = db::query!(
        "SELECT l.kode, l.jenis_kelamin, s.nama,
                CASE WHEN s.data_pribadi_dihapus_at IS NULL THEN s.nomor_santri END
                    AS nomor_santri
         FROM loker l
         LEFT JOIN penitipan p ON p.loker_id = l.id AND p.diambil_at IS NULL
         LEFT JOIN kedatangan k ON k.id = p.kedatangan_id
         LEFT JOIN santri s ON s.id = k.santri_id
           AND (s.deleted_at IS NULL OR s.data_pribadi_dihapus_at IS NOT NULL)
         ORDER BY l.kode, p.dititipkan_at"
    )
    .select()
    .await?;
    baris.iter().map(baca_loker).collect()
}

fn baca_loker(baris: &AnyRow) -> laravel::Result<BarisLoker> {
    let nama: Option<String> = baris.try_get("nama")?;
    let nomor_santri: Option<String> = baris.try_get("nomor_santri")?;
    Ok(BarisLoker {
        kode: baris.try_get("kode")?,
        jenis_kelamin: jenis_kelamin(baris)?,
        pemakai: nama.map(|nama| PemakaiLoker { nomor_santri, nama }),
    })
}

async fn penitipan(rentang: &RentangWaktu) -> laravel::Result<Vec<PenitipanLaporan>> {
    let (awal, akhir) = (ke_timestamp(rentang.awal)?, ke_timestamp(rentang.akhir)?);
    let baris = db::query!(
        "SELECT p.id::text AS id, s.nama, l.kode AS kode_loker, p.dititipkan_at,
                CASE WHEN s.data_pribadi_dihapus_at IS NULL THEN s.nomor_santri END
                    AS nomor_santri,
                p.diambil_at, p.cara_ambil::text AS cara_ambil
         FROM penitipan p JOIN loker l ON l.id = p.loker_id
         JOIN kedatangan k ON k.id = p.kedatangan_id
         JOIN santri s ON s.id = k.santri_id
           AND (s.deleted_at IS NULL OR s.data_pribadi_dihapus_at IS NOT NULL)
         WHERE p.dititipkan_at >= {awal} AND p.dititipkan_at < {akhir}
         ORDER BY p.dititipkan_at, p.id"
    )
    .select()
    .await?;
    let (mut barang, mut kejadian) = (barang(&awal, &akhir).await?, kejadian(&awal, &akhir).await?);
    let baca = |satu: &AnyRow| baca_penitipan(satu, &mut barang, &mut kejadian);
    baris.iter().map(baca).collect()
}

type PerPenitipan<T> = HashMap<String, Vec<T>>;

fn baca_penitipan(
    baris: &AnyRow,
    barang: &mut PerPenitipan<BarangLaporan>,
    kejadian: &mut PerPenitipan<KejadianLaporan>,
) -> laravel::Result<PenitipanLaporan> {
    let id: String = baris.try_get("id")?;
    let cara: Option<String> = baris.try_get("cara_ambil")?;
    Ok(PenitipanLaporan {
        nomor_santri: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        kode_loker: baris.try_get("kode_loker")?,
        barang: barang.remove(&id).unwrap_or_default(),
        dititipkan_at: ke_waktu_sistem(baris.try_get("dititipkan_at")?),
        diambil_at: waktu_opsional(baris, "diambil_at")?,
        cara_ambil: cara.as_deref().and_then(CaraAmbil::dari_kode),
        kejadian: kejadian.remove(&id).unwrap_or_default(),
    })
}

async fn barang(
    awal: &Timestamp,
    akhir: &Timestamp,
) -> laravel::Result<PerPenitipan<BarangLaporan>> {
    let baris = db::query!(
        "SELECT b.penitipan_id::text AS penitipan_id, j.nama AS jenis, b.jumlah, b.keterangan
         FROM barang_titipan b JOIN penitipan p ON p.id = b.penitipan_id
         JOIN jenis_barang j ON j.id = b.jenis_barang_id
         WHERE p.dititipkan_at >= {awal} AND p.dititipkan_at < {akhir}
         ORDER BY j.nama, b.id"
    )
    .select()
    .await?;
    kelompokkan(&baris, baca_barang)
}

fn baca_barang(baris: &AnyRow) -> laravel::Result<BarangLaporan> {
    let jumlah: i32 = baris.try_get("jumlah")?;
    Ok(BarangLaporan {
        jenis: baris.try_get("jenis")?,
        jumlah: u32::try_from(jumlah)?,
        keterangan: baris.try_get("keterangan")?,
    })
}

async fn kejadian(
    awal: &Timestamp,
    akhir: &Timestamp,
) -> laravel::Result<PerPenitipan<KejadianLaporan>> {
    let baris = db::query!(
        "SELECT kj.penitipan_id::text AS penitipan_id, kj.jenis::text AS jenis, kj.keterangan
         FROM kejadian_penitipan kj JOIN penitipan p ON p.id = kj.penitipan_id
         WHERE p.dititipkan_at >= {awal} AND p.dititipkan_at < {akhir}
         ORDER BY kj.dicatat_at, kj.id"
    )
    .select()
    .await?;
    kelompokkan(&baris, baca_kejadian)
}

fn baca_kejadian(baris: &AnyRow) -> laravel::Result<KejadianLaporan> {
    let kode: String = baris.try_get("jenis")?;
    let jenis = JenisKejadian::dari_kode(&kode)
        .ok_or_else(|| laravel::Error::msg("jenis kejadian tak dikenal"))?;
    Ok(KejadianLaporan {
        jenis,
        keterangan: baris.try_get("keterangan")?,
    })
}

/// Baris per `penitipan_id`; urutan dari query tetap.
fn kelompokkan<T>(
    baris: &[AnyRow],
    baca: impl Fn(&AnyRow) -> laravel::Result<T>,
) -> laravel::Result<PerPenitipan<T>> {
    let mut hasil = PerPenitipan::new();
    for satu in baris {
        let id: String = satu.try_get("penitipan_id")?;
        hasil.entry(id).or_insert_with(Vec::new).push(baca(satu)?);
    }
    Ok(hasil)
}
