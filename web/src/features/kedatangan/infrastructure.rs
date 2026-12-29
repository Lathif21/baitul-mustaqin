//! Kedatangan di PostgreSQL (D-78, D-79). Scan masuk juga menandai izin `dipakai` dan menggeser
//! `updated_at` santri: keduanya bagian dari satu aksi, dan pos menarik santri yang berubah.

mod beranda;
mod koreksi;
mod penghuni;
mod riwayat;

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::{
    IzinAktif, KeadaanMasuk, KedatanganAktif, KedatanganKeluar, KedatanganMasuk,
    RepositoriKedatangan,
};
use crate::features::santri::domain::JenisKelamin;
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

pub use beranda::RepositoriBerandaKedatanganDatabase;
pub use koreksi::RepositoriKoreksiKedatanganDatabase;
pub use penghuni::RepositoriPenghuniKamarDatabase;
pub use riwayat::RepositoriRiwayatKedatanganDatabase;

#[derive(Clone, Copy)]
pub struct RepositoriKedatanganDatabase;

impl RepositoriKedatangan for RepositoriKedatanganDatabase {
    async fn keadaan_masuk(
        &self,
        santri_id: &str,
    ) -> Result<Option<KeadaanMasuk>, GalatPenyimpanan> {
        let baris = pilih_keadaan(santri_id)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let keadaan = baris.as_ref().map(baca_keadaan).transpose();
        keadaan.map_err(GalatPenyimpanan::dari)
    }

    async fn jenis_kelamin_kamar(
        &self,
        kamar_id: &str,
    ) -> Result<Option<JenisKelamin>, GalatPenyimpanan> {
        let kode: Option<String> =
            db::query!("SELECT jenis_kelamin FROM kamar WHERE id = {kamar_id}::uuid")
                .scalar()
                .await
                .map_err(GalatPenyimpanan::dari)?;
        Ok(kode.as_deref().and_then(JenisKelamin::dari_kode))
    }

    async fn simpan_masuk(&self, kedatangan: &KedatanganMasuk) -> Result<(), GalatPenyimpanan> {
        let hasil = db::transaction(async |_| sisipkan_masuk(kedatangan).await).await;
        hasil.map_err(GalatPenyimpanan::dari)
    }

    async fn aktif(
        &self,
        kedatangan_id: &str,
    ) -> Result<Option<KedatanganAktif>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT id::text AS id, waktu_masuk FROM kedatangan
             WHERE id = {kedatangan_id}::uuid AND waktu_keluar IS NULL"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        let aktif = baris.as_ref().map(baca_aktif).transpose();
        aktif.map_err(GalatPenyimpanan::dari)
    }

    async fn simpan_keluar(&self, kedatangan: &KedatanganKeluar) -> Result<(), GalatPenyimpanan> {
        let hasil = db::transaction(async |_| perbarui_keluar(kedatangan).await).await;
        hasil.map_err(GalatPenyimpanan::dari)
    }
}

/// Izin aktif terbaru dan domisili terkini; masa berlaku izin diperiksa aturan bersama.
async fn pilih_keadaan(santri_id: &str) -> laravel::Result<Option<AnyRow>> {
    db::query!(
        "SELECT s.jenis_kelamin, s.status_nik <> 'belum_diisi' AS is_nik_valid,
                EXISTS (SELECT 1 FROM kedatangan k
                        WHERE k.santri_id = s.id AND k.waktu_keluar IS NULL) AS is_di_pondok,
                (SELECT max(k.waktu_keluar) FROM kedatangan k
                 WHERE k.santri_id = s.id) AS keluar_terakhir,
                i.id::text AS izin_id, i.kedaluwarsa_at, d.id::text AS domisili_id
         FROM santri s
         LEFT JOIN LATERAL (SELECT id, kedaluwarsa_at FROM izin
                            WHERE santri_id = s.id AND status = 'aktif'
                            ORDER BY diterbitkan_at DESC LIMIT 1) i ON true
         LEFT JOIN LATERAL (SELECT id FROM domisili
                            WHERE santri_id = s.id AND berlaku_sampai IS NULL
                            ORDER BY berlaku_sejak DESC LIMIT 1) d ON true
         WHERE s.id = {santri_id}::uuid AND s.deleted_at IS NULL"
    )
    .select_one()
    .await
}

fn baca_keadaan(baris: &AnyRow) -> laravel::Result<KeadaanMasuk> {
    let kode: String = baris.try_get("jenis_kelamin")?;
    let jenis_kelamin = JenisKelamin::dari_kode(&kode)
        .ok_or_else(|| laravel::Error::msg("jenis kelamin santri tak dikenal"))?;
    let keluar: Option<Timestamp> = baris.try_get("keluar_terakhir")?;
    Ok(KeadaanMasuk {
        jenis_kelamin,
        is_di_pondok: baris.try_get("is_di_pondok")?,
        izin_aktif: baca_izin(baris)?,
        keluar_terakhir: keluar.map(ke_waktu_sistem),
        is_nik_valid: baris.try_get("is_nik_valid")?,
        domisili_id: baris.try_get("domisili_id")?,
    })
}

fn baca_izin(baris: &AnyRow) -> laravel::Result<Option<IzinAktif>> {
    let id: Option<String> = baris.try_get("izin_id")?;
    let kedaluwarsa: Option<Timestamp> = baris.try_get("kedaluwarsa_at")?;
    Ok(id.zip(kedaluwarsa).map(|(id, kedaluwarsa)| IzinAktif {
        id,
        kedaluwarsa_at: ke_waktu_sistem(kedaluwarsa),
    }))
}

fn baca_aktif(baris: &AnyRow) -> laravel::Result<KedatanganAktif> {
    Ok(KedatanganAktif {
        id: baris.try_get("id")?,
        waktu_masuk: ke_waktu_sistem(baris.try_get::<Timestamp>("waktu_masuk")?),
    })
}

async fn sisipkan_masuk(kedatangan: &KedatanganMasuk) -> laravel::Result<()> {
    let sekarang = laravel::now().timestamp();
    sisipkan_kedatangan(kedatangan, sekarang).await?;
    pakai_izin(&kedatangan.izin_id, sekarang).await?;
    sentuh_santri(&kedatangan.id, sekarang).await
}

async fn sisipkan_kedatangan(
    kedatangan: &KedatanganMasuk,
    sekarang: Timestamp,
) -> laravel::Result<()> {
    let (id, santri_id, izin_id) = (&kedatangan.id, &kedatangan.santri_id, &kedatangan.izin_id);
    let (kamar_id, domisili_id) = (&kedatangan.kamar_id, &kedatangan.domisili_id);
    let (oleh, perangkat_id) = (&kedatangan.dicatat_oleh, &kedatangan.perangkat_id);
    let masuk = ke_timestamp(kedatangan.waktu_masuk)?;
    db::query!(
        "INSERT INTO kedatangan (id, santri_id, izin_id, kamar_id, domisili_id, waktu_masuk,
                                 dicatat_masuk_oleh, perangkat_id, created_at, updated_at)
         VALUES ({id}::uuid, {santri_id}::uuid, {izin_id}::uuid, {kamar_id}::uuid,
                 {domisili_id}::uuid, {masuk}, {oleh}::uuid, {perangkat_id}::uuid,
                 {sekarang}, {sekarang})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn pakai_izin(izin_id: &str, sekarang: Timestamp) -> laravel::Result<()> {
    db::query!(
        "UPDATE izin SET status = 'dipakai', updated_at = {sekarang} WHERE id = {izin_id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}

async fn perbarui_keluar(kedatangan: &KedatanganKeluar) -> laravel::Result<()> {
    let (id, oleh) = (&kedatangan.id, &kedatangan.dicatat_oleh);
    let alasan = &kedatangan.alasan_keluar_awal;
    let keluar = ke_timestamp(kedatangan.waktu_keluar)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "UPDATE kedatangan SET waktu_keluar = {keluar}, dicatat_keluar_oleh = {oleh}::uuid,
                alasan_keluar_awal = {alasan}, updated_at = {sekarang}
         WHERE id = {id}::uuid"
    )
    .update()
    .await?;
    sentuh_santri(id, sekarang).await
}

/// Pos menarik santri yang berubah sejak cursor-nya, termasuk status di pondok (D-78).
async fn sentuh_santri(kedatangan_id: &str, sekarang: Timestamp) -> laravel::Result<()> {
    db::query!(
        "UPDATE santri SET updated_at = {sekarang}
         WHERE id = (SELECT santri_id FROM kedatangan WHERE id = {kedatangan_id}::uuid)"
    )
    .update()
    .await?;
    Ok(())
}
