//! Query pencarian dan ringkasan santri (SAN-03, D-61). Setiap jenis kata kunci punya query
//! sendiri agar memakai indeksnya: `nomor_santri`, `nik`, atau `tanggal_lahir`.

use laravel::db::{self, AnyRow};
use laravel::time::civil::Date;

#[cfg(test)]
use crate::bersama::Tanggal;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::nik::domain::StatusNik;
use crate::features::santri::domain::{
    BATAS_HASIL_CARI, DomisiliTampil, HasilCari, JenisKelamin, KataKunciSantri, ProfilRingkas,
    RingkasanSantri,
};
use crate::features::wilayah::domain::KodeWilayah;
use crate::waktu::{ke_date, ke_tanggal};

use super::repositori_domisili::riwayat_domisili;

pub async fn cari(kata: &KataKunciSantri, cakupan: &CakupanWilayah) -> laravel::Result<HasilCari> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    let baris = match kata {
        KataKunciSantri::Nomor(nomor) => cari_nomor(nomor.nilai(), kabkota).await?,
        KataKunciSantri::Nik(nik) => cari_nik(nik.nilai(), kabkota).await?,
        KataKunciSantri::NamaTanggalLahir {
            nama,
            tanggal_lahir,
        } => {
            let tanggal = ke_date(tanggal_lahir)?;
            cari_nama(&pola_ilike(nama), tanggal, kabkota).await?
        }
    };
    hasil_cari(&baris)
}

/// Satu baris lebih dari batas diambil untuk tahu apakah masih ada hasil lain.
fn hasil_cari(baris: &[AnyRow]) -> laravel::Result<HasilCari> {
    let mut santri = baris
        .iter()
        .map(baca_ringkasan)
        .collect::<laravel::Result<Vec<_>>>()?;
    let ada_lainnya = santri.len() > BATAS_HASIL_CARI;
    santri.truncate(BATAS_HASIL_CARI);
    Ok(HasilCari {
        santri,
        ada_lainnya,
    })
}

async fn cari_nomor(nomor: &str, kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                k.nama AS nama_kabkota
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.nomor_santri = {nomor} AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select()
    .await
}

async fn cari_nik(nik: &str, kabkota: Option<&str>) -> laravel::Result<Vec<AnyRow>> {
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                k.nama AS nama_kabkota
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.nik = {nik} AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select()
    .await
}

async fn cari_nama(
    pola: &str,
    tanggal: Date,
    kabkota: Option<&str>,
) -> laravel::Result<Vec<AnyRow>> {
    let batas = i64::try_from(BATAS_HASIL_CARI)? + 1;
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                k.nama AS nama_kabkota
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         WHERE s.tanggal_lahir = {tanggal} AND s.nama ILIKE {pola} AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})
         ORDER BY s.nama, s.id LIMIT {batas}"
    )
    .select()
    .await
}

/// Sebagian nama untuk ILIKE: `%`, `_`, dan `\` yang diketik dicari apa adanya.
fn pola_ilike(nama: &str) -> String {
    let mut pola = String::from("%");
    for huruf in nama.chars() {
        if matches!(huruf, '%' | '_' | '\\') {
            pola.push('\\');
        }
        pola.push(huruf);
    }
    pola.push('%');
    pola
}

fn baca_ringkasan(baris: &AnyRow) -> laravel::Result<RingkasanSantri> {
    let jenis_kelamin: String = baris.try_get("jenis_kelamin")?;
    let tanggal_lahir: Option<Date> = baris.try_get("tanggal_lahir")?;
    Ok(RingkasanSantri {
        id: baris.try_get("id")?,
        nomor: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        jenis_kelamin: JenisKelamin::dari_kode(&jenis_kelamin)
            .ok_or_else(|| laravel::Error::msg("jenis kelamin santri tidak dikenal"))?,
        tanggal_lahir: tanggal_lahir.map(ke_tanggal).transpose()?,
        nama_kabkota: baris.try_get("nama_kabkota")?,
    })
}

/// Ringkasan beserta riwayat domisilinya (SAN-04), bila santri itu termasuk cakupan.
pub async fn ringkasan(
    id: &str,
    cakupan: &CakupanWilayah,
) -> laravel::Result<Option<ProfilRingkas>> {
    let Some(baris) = baris_ringkasan(id, cakupan).await? else {
        return Ok(None);
    };
    let mut profil = baca_profil(&baris)?;
    profil.riwayat_domisili = riwayat_domisili(id).await?;
    Ok(Some(profil))
}

async fn baris_ringkasan(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<Option<AnyRow>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tanggal_lahir,
                s.tempat_lahir, s.status_nik, s.foto_path IS NOT NULL AS ada_foto,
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

fn baca_profil(baris: &AnyRow) -> laravel::Result<ProfilRingkas> {
    let status_nik: String = baris.try_get("status_nik")?;
    Ok(ProfilRingkas {
        santri: baca_ringkasan(baris)?,
        tempat_lahir: baris.try_get("tempat_lahir")?,
        status_nik: StatusNik::dari_kode(&status_nik)
            .ok_or_else(|| laravel::Error::msg("status NIK tidak dikenal"))?,
        is_ada_foto: baris.try_get("ada_foto")?,
        domisili: baca_domisili(baris)?,
        riwayat_domisili: Vec::new(),
    })
}

pub(super) fn baca_domisili(baris: &AnyRow) -> laravel::Result<Option<DomisiliTampil>> {
    let nama_kabkota: Option<String> = baris.try_get("nama_kabkota")?;
    let Some(nama_kabkota) = nama_kabkota else {
        return Ok(None);
    };
    let kode_desa: Option<String> = baris.try_get("kode_desa")?;
    Ok(Some(DomisiliTampil {
        kode_desa: kode_desa.as_deref().map(KodeWilayah::dari).transpose()?,
        nama_desa: baris.try_get("nama_desa")?,
        nama_kecamatan: baris.try_get("nama_kecamatan")?,
        nama_kabkota,
        alamat_detail: baris.try_get("alamat_detail")?,
        rt: baris.try_get("rt")?,
        rw: baris.try_get("rw")?,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn san_03_pola_nama_mencari_tanda_persen_dan_garis_bawah_apa_adanya() {
        assert_eq!(pola_ilike("Ahmad"), "%Ahmad%");
        assert_eq!(pola_ilike("50%_a\\b"), "%50\\%\\_a\\\\b%");
    }

    #[test]
    fn tanggal_tetap_sama_bolak_balik() {
        let tanggal = Tanggal::dari(1999, 3, 12).unwrap();
        assert_eq!(ke_tanggal(ke_date(&tanggal).unwrap()).unwrap(), tanggal);
    }
}
