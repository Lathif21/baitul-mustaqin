//! Query profil santri (SAN-05) dan daftar santri (SAN-06), keduanya dibatasi cakupan (D-55).

use laravel::db::{self, AnyRow};
use laravel::time::civil::Date;

use crate::features::akun::domain::CakupanWilayah;
use crate::features::nik::domain::StatusNik;
use crate::features::santri::domain::{
    BarisDaftar, DataDiriProfil, FilterDaftar, HalamanDaftar, KedatanganProfil, ProfilSantri,
    SaringanDaftar, UKURAN_HALAMAN_DAFTAR,
};
use crate::waktu::ke_tanggal;

use super::pencarian_santri::{baca_domisili, baca_ringkasan};
use super::repositori_domisili::riwayat_domisili;

/// Profil beserta riwayat domisilinya (SAN-04), bila santri itu termasuk cakupan.
pub async fn profil(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<Option<ProfilSantri>> {
    let Some(baris) = baris_profil(id, cakupan).await? else {
        return Ok(None);
    };
    let mut profil = baca_profil(&baris)?;
    profil.riwayat_domisili = riwayat_domisili(id).await?;
    Ok(Some(profil))
}

async fn baris_profil(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<Option<AnyRow>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                s.tempat_lahir, s.status_nik, s.foto_path IS NOT NULL AS ada_foto,
                s.nik, s.no_hp, s.email, s.pekerjaan, s.tanggal_masuk_pertama,
                s.jumlah_kedatangan_sebelumnya, s.perlu_cek_kedatangan,
                k.nama AS nama_kabkota, kc.nama AS nama_kecamatan, ds.nama AS nama_desa,
                d.kode_desa, d.alamat_detail, d.rt, d.rw
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         LEFT JOIN wilayah ds ON ds.kode = d.kode_desa
         LEFT JOIN wilayah kc ON kc.kode = ds.kode_induk
         WHERE s.id = {id}::uuid AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select_one()
    .await
}

fn baca_profil(baris: &AnyRow) -> laravel::Result<ProfilSantri> {
    let status_nik: String = baris.try_get("status_nik")?;
    Ok(ProfilSantri {
        santri: baca_ringkasan(baris)?,
        tempat_lahir: baris.try_get("tempat_lahir")?,
        status_nik: StatusNik::dari_kode(&status_nik)
            .ok_or_else(|| laravel::Error::msg("status NIK tidak dikenal"))?,
        is_ada_foto: baris.try_get("ada_foto")?,
        domisili: baca_domisili(baris)?,
        riwayat_domisili: Vec::new(),
        data_diri: baca_data_diri(baris)?,
        kedatangan: baca_kedatangan(baris)?,
    })
}

fn baca_data_diri(baris: &AnyRow) -> laravel::Result<DataDiriProfil> {
    Ok(DataDiriProfil {
        nik: baris.try_get("nik")?,
        no_hp: baris.try_get("no_hp")?,
        email: baris.try_get("email")?,
        pekerjaan: baris.try_get("pekerjaan")?,
    })
}

fn baca_kedatangan(baris: &AnyRow) -> laravel::Result<KedatanganProfil> {
    let masuk_pertama: Option<Date> = baris.try_get("tanggal_masuk_pertama")?;
    Ok(KedatanganProfil {
        tanggal_masuk_pertama: masuk_pertama.map(ke_tanggal).transpose()?,
        sebelumnya: baca_sebelumnya(baris)?,
        is_perlu_cek: baris.try_get("perlu_cek_kedatangan")?,
    })
}

fn baca_sebelumnya(baris: &AnyRow) -> laravel::Result<Option<u32>> {
    let jumlah: Option<i32> = baris.try_get("jumlah_kedatangan_sebelumnya")?;
    Ok(jumlah.map(u32::try_from).transpose()?)
}

/// Satu baris lebih dari ukuran halaman diambil untuk tahu apakah ada halaman berikutnya.
pub async fn daftar(
    filter: &FilterDaftar,
    cakupan: &CakupanWilayah,
) -> laravel::Result<HalamanDaftar> {
    let baris = baris_daftar(filter, cakupan).await?;
    let mut santri = baris
        .iter()
        .map(baca_baris_daftar)
        .collect::<laravel::Result<Vec<_>>>()?;
    let ukuran = usize::try_from(UKURAN_HALAMAN_DAFTAR)?;
    let ada_berikutnya = santri.len() > ukuran;
    santri.truncate(ukuran);
    Ok(HalamanDaftar {
        santri,
        ada_berikutnya,
    })
}

async fn baris_daftar(
    filter: &FilterDaftar,
    cakupan: &CakupanWilayah,
) -> laravel::Result<Vec<AnyRow>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    let (belum_diisi_saja, belum_lengkap_saja) = penanda_saringan(filter.saringan);
    let (batas, lewati) = potongan_halaman(filter.halaman);
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                k.nama AS nama_kabkota, s.jumlah_kedatangan_sebelumnya
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
           AND (NOT {belum_diisi_saja} OR s.jumlah_kedatangan_sebelumnya IS NULL)
           AND (NOT {belum_lengkap_saja} OR s.foto_path IS NULL OR s.nik IS NULL
                OR s.jumlah_kedatangan_sebelumnya IS NULL)
         ORDER BY s.nomor_santri NULLS LAST, s.id LIMIT {batas} OFFSET {lewati}"
    )
    .select()
    .await
}

/// LIMIT dan OFFSET halaman itu: satu baris lebih untuk tahu apakah ada halaman berikutnya.
fn potongan_halaman(halaman: u32) -> (i64, i64) {
    let ukuran = i64::from(UKURAN_HALAMAN_DAFTAR);
    (ukuran + 1, i64::from(halaman.max(1) - 1) * ukuran)
}

/// Penanda query: (belum diisi saja, belum lengkap saja).
fn penanda_saringan(saringan: SaringanDaftar) -> (bool, bool) {
    match saringan {
        SaringanDaftar::Semua => (false, false),
        SaringanDaftar::KedatanganBelumDiisi => (true, false),
        SaringanDaftar::BelumLengkap => (false, true),
    }
}

fn baca_baris_daftar(baris: &AnyRow) -> laravel::Result<BarisDaftar> {
    Ok(BarisDaftar {
        santri: baca_ringkasan(baris)?,
        sebelumnya: baca_sebelumnya(baris)?,
    })
}
