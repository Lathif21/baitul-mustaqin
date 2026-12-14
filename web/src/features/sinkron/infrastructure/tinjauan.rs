//! Aksi pos yang ditolak di PostgreSQL (OFF-02, D-83). Santri aksi dibaca dari `isi.santri_id`
//! (scan masuk) atau lewat `isi.kedatangan_id` (scan keluar), dicocokkan sebagai teks agar isi
//! yang bukan UUID tidak menunjuk santri. DPD hanya membaca aksi yang santrinya berdomisili
//! terkini di kab/kotanya (D-55).

use laravel::db::{self, AnyRow};
use laravel::time::Timestamp;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::sinkron::domain::{
    AksiDitolak, FilterAksiPos, HalamanAksiPos, Penolakan, RepositoriTinjauan, SantriAksi,
    TandaTinjau, Tinjauan, UKURAN_HALAMAN_AKSI_POS,
};
use crate::waktu::{ke_timestamp, ke_waktu_sistem};

#[derive(Clone, Copy)]
pub struct RepositoriTinjauanDatabase;

/// Saringan satu query baca: satu aksi menurut ID dengan status apa pun selain diterima, atau satu
/// halaman menurut status.
struct Saringan<'a> {
    id: Option<&'a str>,
    status: Vec<&'static str>,
    kabkota: Option<&'a str>,
    batas: i64,
    lewati: i64,
}

impl RepositoriTinjauan for RepositoriTinjauanDatabase {
    async fn daftar(
        &self,
        filter: &FilterAksiPos,
        cakupan: &CakupanWilayah,
    ) -> Result<HalamanAksiPos, GalatPenyimpanan> {
        daftar(filter, cakupan)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn jumlah_perlu_ditinjau(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<u64, GalatPenyimpanan> {
        let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
        hitung(kabkota).await.map_err(GalatPenyimpanan::dari)
    }

    async fn temukan(
        &self,
        aksi_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<AksiDitolak>, GalatPenyimpanan> {
        temukan(aksi_id, cakupan)
            .await
            .map_err(GalatPenyimpanan::dari)
    }

    async fn tandai(&self, tanda: &TandaTinjau) -> Result<(), GalatPenyimpanan> {
        tandai(tanda).await.map_err(GalatPenyimpanan::dari)
    }
}

async fn daftar(
    filter: &FilterAksiPos,
    cakupan: &CakupanWilayah,
) -> laravel::Result<HalamanAksiPos> {
    let baris = pilih(&saringan_halaman(filter, cakupan)).await?;
    let mut aksi = baris
        .iter()
        .map(baca_aksi)
        .collect::<laravel::Result<Vec<_>>>()?;
    let ukuran = usize::try_from(UKURAN_HALAMAN_AKSI_POS)?;
    let ada_berikutnya = aksi.len() > ukuran;
    aksi.truncate(ukuran);
    Ok(HalamanAksiPos {
        aksi,
        ada_berikutnya,
    })
}

/// LIMIT dan OFFSET: satu baris lebih untuk tahu apakah ada halaman berikutnya.
fn saringan_halaman<'a>(filter: &FilterAksiPos, cakupan: &'a CakupanWilayah) -> Saringan<'a> {
    let ukuran = i64::from(UKURAN_HALAMAN_AKSI_POS);
    Saringan {
        id: None,
        status: vec![filter.status.kode()],
        kabkota: cakupan.kode_kabkota().map(|kode| kode.nilai()),
        batas: ukuran + 1,
        lewati: i64::from(filter.halaman.max(1) - 1) * ukuran,
    }
}

/// Mengunci baris aksi sampai transaksi selesai, agar dua tinjauan bersamaan berjalan berurutan.
async fn temukan(aksi_id: &str, cakupan: &CakupanWilayah) -> laravel::Result<Option<AksiDitolak>> {
    db::query!("SELECT 1 AS ada FROM aksi_perangkat WHERE id = {aksi_id}::uuid FOR UPDATE")
        .select_one()
        .await?;
    let saringan = Saringan {
        id: Some(aksi_id),
        status: vec!["ditolak", "ditinjau"],
        kabkota: cakupan.kode_kabkota().map(|kode| kode.nilai()),
        batas: 1,
        lewati: 0,
    };
    pilih(&saringan).await?.first().map(baca_aksi).transpose()
}

async fn pilih(saringan: &Saringan<'_>) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT a.id::text AS id, a.jenis, a.terjadi_at, a.alasan_tolak, pr.nama AS perangkat,
                pp.username AS admin_pos, s.id::text AS santri_id, s.nomor_santri, s.nama,
                pt.username AS peninjau, a.ditinjau_at, a.catatan_tinjau
         FROM aksi_perangkat a JOIN perangkat pr ON pr.id = a.perangkat_id
         LEFT JOIN pengguna pp ON pp.id = a.pengguna_id
         LEFT JOIN pengguna pt ON pt.id = a.ditinjau_oleh
         LEFT JOIN kedatangan k ON k.id::text = lower(a.isi->>'kedatangan_id')
         LEFT JOIN santri s ON s.deleted_at IS NULL
              AND s.id::text = COALESCE(lower(a.isi->>'santri_id'), k.santri_id::text)
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE a.status IN ({...saringan.status}) AND a.id = COALESCE({saringan.id}::uuid, a.id)
           AND ({saringan.kabkota}::text IS NULL OR d.kode_kabkota = {saringan.kabkota})
         ORDER BY a.terjadi_at DESC, a.id DESC LIMIT {saringan.batas} OFFSET {saringan.lewati}"
    )
    .select()
    .await
}

async fn hitung(kabkota: Option<&str>) -> laravel::Result<u64> {
    let jumlah: Option<i64> = db::query!(
        "SELECT count(*) FROM aksi_perangkat a
         LEFT JOIN kedatangan k ON k.id::text = lower(a.isi->>'kedatangan_id')
         LEFT JOIN santri s ON s.deleted_at IS NULL
              AND s.id::text = COALESCE(lower(a.isi->>'santri_id'), k.santri_id::text)
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         WHERE a.status = 'ditolak' AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .scalar()
    .await?;
    Ok(u64::try_from(jumlah.unwrap_or_default())?)
}

async fn tandai(tanda: &TandaTinjau) -> laravel::Result<()> {
    let (aksi_id, oleh, catatan) = (&tanda.aksi_id, &tanda.oleh, tanda.catatan.teks());
    let waktu = ke_timestamp(tanda.waktu)?;
    let sekarang = laravel::now().timestamp();
    db::query!(
        "UPDATE aksi_perangkat
         SET status = 'ditinjau', ditinjau_oleh = {oleh}::uuid, ditinjau_at = {waktu},
             catatan_tinjau = {catatan}, updated_at = {sekarang}
         WHERE id = {aksi_id}::uuid AND status = 'ditolak'"
    )
    .update()
    .await?;
    Ok(())
}

fn baca_aksi(baris: &AnyRow) -> laravel::Result<AksiDitolak> {
    let kode: String = baris.try_get("alasan_tolak")?;
    let penolakan = Penolakan::dari_kode(&kode);
    let penolakan = penolakan.ok_or_else(|| laravel::Error::msg("alasan tolak tak dikenal"))?;
    Ok(AksiDitolak {
        id: baris.try_get("id")?,
        jenis: baris.try_get("jenis")?,
        terjadi_at: ke_waktu_sistem(baris.try_get::<Timestamp>("terjadi_at")?),
        perangkat: baris.try_get("perangkat")?,
        admin_pos: baris.try_get("admin_pos")?,
        penolakan,
        santri: baca_santri(baris)?,
        tinjauan: baca_tinjauan(baris)?,
    })
}

fn baca_santri(baris: &AnyRow) -> laravel::Result<Option<SantriAksi>> {
    let Some(id) = baris.try_get::<Option<String>>("santri_id")? else {
        return Ok(None);
    };
    Ok(Some(SantriAksi {
        id,
        nomor: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
    }))
}

fn baca_tinjauan(baris: &AnyRow) -> laravel::Result<Option<Tinjauan>> {
    let Some(waktu) = baris.try_get::<Option<Timestamp>>("ditinjau_at")? else {
        return Ok(None);
    };
    Ok(Some(Tinjauan {
        oleh: baris.try_get("peninjau")?,
        waktu: ke_waktu_sistem(waktu),
        catatan: baris.try_get("catatan_tinjau")?,
    }))
}
