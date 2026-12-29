//! Koreksi kedatangan di PostgreSQL (KED-04, D-85). Baris santri dikunci agar pengecekan tumpang
//! tindih dan perubahannya tidak didahului penulisan lain; exclusion constraint tetap menjaga.
//! Kedatangan dan santri digeser `updated_at`-nya agar pos menarik koreksi itu (D-78).

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::{
    GagalSimpanKoreksi, KedatanganUntukKoreksi, KolomKoreksi, KoreksiBaru, KoreksiTercatat,
    PerubahanWaktu, RepositoriKoreksiKedatangan,
};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

#[derive(Clone, Copy)]
pub struct RepositoriKoreksiKedatanganDatabase;

impl RepositoriKoreksiKedatangan for RepositoriKoreksiKedatanganDatabase {
    async fn temukan(
        &self,
        kedatangan_id: &str,
    ) -> Result<Option<KedatanganUntukKoreksi>, GalatPenyimpanan> {
        let baris = pilih_kedatangan(kedatangan_id).await;
        let baris = baris.map_err(GalatPenyimpanan::dari)?;
        let kedatangan = baris.as_ref().map(baca_kedatangan).transpose();
        kedatangan.map_err(GalatPenyimpanan::dari)
    }

    async fn riwayat_koreksi(
        &self,
        kedatangan_id: &str,
    ) -> Result<Vec<KoreksiTercatat>, GalatPenyimpanan> {
        let semua = pilih_koreksi(kedatangan_id).await;
        let semua = semua.map_err(GalatPenyimpanan::dari)?;
        let koreksi: laravel::Result<Vec<_>> = semua.iter().map(baca_koreksi).collect();
        koreksi.map_err(GalatPenyimpanan::dari)
    }

    async fn simpan(&self, koreksi: &KoreksiBaru) -> Result<(), GagalSimpanKoreksi> {
        let hasil = db::transaction(async |_| simpan_koreksi(koreksi).await).await;
        match hasil.map_err(GalatPenyimpanan::dari)? {
            true => Ok(()),
            false => Err(GagalSimpanKoreksi::TumpangTindih),
        }
    }
}

async fn pilih_kedatangan(kedatangan_id: &str) -> laravel::Result<Option<AnyRow>> {
    db::query!(
        "SELECT k.id::text AS id, s.id::text AS santri_id, s.nama, s.nomor_santri,
                k.waktu_masuk, k.waktu_keluar
         FROM kedatangan k JOIN santri s ON s.id = k.santri_id AND s.deleted_at IS NULL
         WHERE k.id = {kedatangan_id}::uuid"
    )
    .select_one()
    .await
}

fn baca_kedatangan(baris: &AnyRow) -> laravel::Result<KedatanganUntukKoreksi> {
    let keluar: Option<Timestamp> = baris.try_get("waktu_keluar")?;
    Ok(KedatanganUntukKoreksi {
        id: baris.try_get("id")?,
        santri_id: baris.try_get("santri_id")?,
        nama_santri: baris.try_get("nama")?,
        nomor_santri: baris.try_get("nomor_santri")?,
        waktu_masuk: ke_waktu_sistem(baris.try_get("waktu_masuk")?),
        waktu_keluar: keluar.map(ke_waktu_sistem),
    })
}

async fn pilih_koreksi(kedatangan_id: &str) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT kk.kolom, kk.nilai_lama, kk.nilai_baru, kk.alasan, p.username AS oleh,
                kk.created_at
         FROM koreksi_kedatangan kk LEFT JOIN pengguna p ON p.id = kk.oleh
         WHERE kk.kedatangan_id = {kedatangan_id}::uuid
         ORDER BY kk.created_at DESC, kk.id DESC"
    )
    .select()
    .await
}

fn baca_koreksi(baris: &AnyRow) -> laravel::Result<KoreksiTercatat> {
    let kode: String = baris.try_get("kolom")?;
    let kolom = KolomKoreksi::dari_kode(&kode)
        .ok_or_else(|| laravel::Error::msg("kolom koreksi tak dikenal"))?;
    Ok(KoreksiTercatat {
        kolom,
        nilai_lama: ke_waktu_sistem(baris.try_get("nilai_lama")?),
        nilai_baru: ke_waktu_sistem(baris.try_get("nilai_baru")?),
        alasan: baris.try_get("alasan")?,
        oleh: baris.try_get("oleh")?,
        waktu: ke_waktu_sistem(baris.try_get("created_at")?),
    })
}

/// Benar bila tersimpan; salah bila rentang barunya beririsan dengan kedatangan lain.
async fn simpan_koreksi(koreksi: &KoreksiBaru) -> laravel::Result<bool> {
    let rentang = RentangBaru::dari(koreksi)?;
    kunci_santri(&koreksi.santri_id).await?;
    if tumpang_tindih(&koreksi.kedatangan_id, &rentang).await? {
        return Ok(false);
    }
    let sekarang = laravel::now().timestamp();
    ubah_kedatangan(koreksi, &rentang, sekarang).await?;
    for perubahan in &koreksi.perubahan {
        sisipkan_koreksi(koreksi, perubahan).await?;
    }
    sentuh_santri(&koreksi.santri_id, sekarang).await?;
    Ok(true)
}

/// Nilai baru per kolom; kolom yang tidak berubah tetap memakai nilai di basis data.
struct RentangBaru {
    masuk: Option<Timestamp>,
    keluar: Option<Timestamp>,
}

impl RentangBaru {
    fn dari(koreksi: &KoreksiBaru) -> laravel::Result<Self> {
        let nilai = |kolom| {
            let perubahan = koreksi.perubahan.iter().find(|p| p.kolom == kolom);
            perubahan.map(|p| ke_timestamp(p.baru)).transpose()
        };
        Ok(Self {
            masuk: nilai(KolomKoreksi::WaktuMasuk)?,
            keluar: nilai(KolomKoreksi::WaktuKeluar)?,
        })
    }
}

async fn kunci_santri(santri_id: &str) -> laravel::Result<()> {
    db::query!("SELECT 1 FROM santri WHERE id = {santri_id}::uuid FOR UPDATE")
        .select()
        .await?;
    Ok(())
}

async fn tumpang_tindih(kedatangan_id: &str, rentang: &RentangBaru) -> laravel::Result<bool> {
    let ada: Option<bool> = db::query!(
        "SELECT EXISTS (
            SELECT 1 FROM kedatangan k
            JOIN kedatangan lain ON lain.santri_id = k.santri_id AND lain.id <> k.id
            WHERE k.id = {kedatangan_id}::uuid
              AND tstzrange(lain.waktu_masuk, lain.waktu_keluar)
                  && tstzrange(COALESCE({rentang.masuk}::timestamptz, k.waktu_masuk),
                               COALESCE({rentang.keluar}::timestamptz, k.waktu_keluar)))"
    )
    .scalar()
    .await?;
    Ok(ada.unwrap_or(false))
}

async fn ubah_kedatangan(
    koreksi: &KoreksiBaru,
    rentang: &RentangBaru,
    sekarang: Timestamp,
) -> laravel::Result<()> {
    let id = &koreksi.kedatangan_id;
    db::query!(
        "UPDATE kedatangan
         SET waktu_masuk = COALESCE({rentang.masuk}::timestamptz, waktu_masuk),
             waktu_keluar = COALESCE({rentang.keluar}::timestamptz, waktu_keluar),
             updated_at = {sekarang}
         WHERE id = {id}::uuid"
    )
    .update()
    .await?;
    Ok(())
}

async fn sisipkan_koreksi(
    koreksi: &KoreksiBaru,
    perubahan: &PerubahanWaktu,
) -> laravel::Result<()> {
    let id = laravel::str::uuid7().to_string();
    let (kedatangan_id, oleh) = (&koreksi.kedatangan_id, &koreksi.oleh);
    let (kolom, alasan) = (perubahan.kolom.kode(), koreksi.alasan.teks());
    let (lama, baru) = (ke_timestamp(perubahan.lama)?, ke_timestamp(perubahan.baru)?);
    let waktu = ke_timestamp(koreksi.waktu)?;
    db::query!(
        "INSERT INTO koreksi_kedatangan (id, kedatangan_id, kolom, nilai_lama, nilai_baru, alasan,
                                         oleh, created_at, updated_at)
         VALUES ({id}::uuid, {kedatangan_id}::uuid, {kolom}, {lama}, {baru}, {alasan},
                 {oleh}::uuid, {waktu}, {waktu})"
    )
    .insert()
    .await?;
    Ok(())
}

/// Pos menarik santri yang berubah, termasuk keluar terakhir untuk jeda (D-78).
async fn sentuh_santri(santri_id: &str, sekarang: Timestamp) -> laravel::Result<()> {
    db::query!("UPDATE santri SET updated_at = {sekarang} WHERE id = {santri_id}::uuid")
        .update()
        .await?;
    Ok(())
}
