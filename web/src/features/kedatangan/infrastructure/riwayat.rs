//! Kedatangan santri untuk profil (SAN-05, D-82). Santri yang dihapus atau di luar cakupan lewat
//! domisili terkini tidak punya kedatangan yang terbaca (D-55). Isi penitipan hanya dimuat untuk
//! kedatangan aktif; kedatangan lain membawa ID penitipannya saja (TTP-04).

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::{
    BarangTercatat, KedatanganTercatat, PenitipanTercatat, RepositoriRiwayatKedatangan,
};
use crate::waktu::ke_waktu_sistem;

#[derive(Clone, Copy)]
pub struct RepositoriRiwayatKedatanganDatabase;

impl RepositoriRiwayatKedatangan for RepositoriRiwayatKedatanganDatabase {
    async fn kedatangan_santri(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<KedatanganTercatat>, GalatPenyimpanan> {
        let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
        muat(santri_id, kabkota)
            .await
            .map_err(GalatPenyimpanan::dari)
    }
}

async fn muat(santri_id: &str, kabkota: Option<&str>) -> laravel::Result<Vec<KedatanganTercatat>> {
    let mut hasil = Vec::new();
    for baris in pilih_kedatangan(santri_id, kabkota).await? {
        let mut kedatangan = baca_kedatangan(&baris)?;
        if let Some(penitipan_id) = kedatangan
            .penitipan_id
            .as_deref()
            .filter(|_| kedatangan.is_aktif())
        {
            kedatangan.penitipan = Some(baca_penitipan(&baris, penitipan_id).await?);
        }
        hasil.push(kedatangan);
    }
    Ok(hasil)
}

async fn pilih_kedatangan(santri_id: &str, kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT k.id::text AS id, k.waktu_masuk, k.waktu_keluar, km.nomor AS nomor_kamar,
                k.alasan_keluar_awal, p.id::text AS penitipan_id, l.kode AS kode_loker,
                p.dititipkan_at
         FROM kedatangan k
         JOIN santri s ON s.id = k.santri_id AND s.deleted_at IS NULL
         JOIN kamar km ON km.id = k.kamar_id
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN penitipan p ON p.kedatangan_id = k.id
         LEFT JOIN loker l ON l.id = p.loker_id
         WHERE k.santri_id = {santri_id}::uuid
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
         ORDER BY k.waktu_masuk"
    )
    .select()
    .await
}

fn baca_kedatangan(baris: &AnyRow) -> laravel::Result<KedatanganTercatat> {
    let waktu_keluar: Option<Timestamp> = baris.try_get("waktu_keluar")?;
    Ok(KedatanganTercatat {
        id: baris.try_get("id")?,
        waktu_masuk: ke_waktu_sistem(baris.try_get("waktu_masuk")?),
        waktu_keluar: waktu_keluar.map(ke_waktu_sistem),
        nomor_kamar: baris.try_get("nomor_kamar")?,
        alasan_keluar_awal: baris.try_get("alasan_keluar_awal")?,
        penitipan_id: baris.try_get("penitipan_id")?,
        penitipan: None,
    })
}

async fn baca_penitipan(baris: &AnyRow, penitipan_id: &str) -> laravel::Result<PenitipanTercatat> {
    Ok(PenitipanTercatat {
        kode_loker: baris.try_get("kode_loker")?,
        dititipkan_at: ke_waktu_sistem(baris.try_get("dititipkan_at")?),
        barang: barang(penitipan_id).await?,
    })
}

/// Barang urut saat dicatat (ID UUIDv7 dari perangkat).
async fn barang(penitipan_id: &str) -> laravel::Result<Vec<BarangTercatat>> {
    let semua = db::query!(
        "SELECT j.nama AS jenis, b.jumlah, b.keterangan
         FROM barang_titipan b JOIN jenis_barang j ON j.id = b.jenis_barang_id
         WHERE b.penitipan_id = {penitipan_id}::uuid
         ORDER BY b.id"
    )
    .select()
    .await?;
    semua.iter().map(baca_barang).collect()
}

fn baca_barang(baris: &AnyRow) -> laravel::Result<BarangTercatat> {
    let jumlah: i32 = baris.try_get("jumlah")?;
    Ok(BarangTercatat {
        jenis: baris.try_get("jenis")?,
        jumlah: u32::try_from(jumlah)?,
        keterangan: baris.try_get("keterangan")?,
    })
}
