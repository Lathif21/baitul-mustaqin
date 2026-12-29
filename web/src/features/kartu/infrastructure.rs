//! Isi kartu dari PostgreSQL dan QR nomor santri sebagai SVG (KRT-01, D-23).

use laravel::db::{self, AnyRow};
use laravel::time::civil::Date;
use qrcode::QrCode;
use qrcode::render::svg;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kartu::domain::{AlamatKartu, IsiKartu, RepositoriKartu};
use crate::features::santri::domain::JenisKelamin;
use crate::waktu::ke_tanggal;

pub struct RepositoriKartuDatabase;

impl RepositoriKartu for RepositoriKartuDatabase {
    async fn isi(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<IsiKartu>, GalatPenyimpanan> {
        let baris = baris_kartu(santri_id, cakupan)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let isi = baris.as_ref().map(baca_kartu).transpose();
        isi.map_err(GalatPenyimpanan::dari)
    }
}

/// Santri yang belum dihapus dengan domisili terkini dan nama wilayahnya sampai provinsi.
async fn baris_kartu(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<Option<AnyRow>> {
    let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
    db::query!(
        "SELECT s.id::text AS id, s.nomor_santri, s.nama, s.jenis_kelamin, s.tempat_lahir,
                s.tanggal_lahir, s.pekerjaan, s.foto_path IS NOT NULL AS ada_foto,
                d.alamat_detail, d.rt, d.rw, ds.nama AS nama_desa, kc.nama AS nama_kecamatan,
                k.nama AS nama_kabkota, p.nama AS nama_provinsi
         FROM santri s
         LEFT JOIN domisili d ON d.santri_id = s.id AND d.berlaku_sampai IS NULL
         LEFT JOIN wilayah k ON k.kode = d.kode_kabkota
         LEFT JOIN wilayah p ON p.kode = k.kode_induk
         LEFT JOIN wilayah ds ON ds.kode = d.kode_desa
         LEFT JOIN wilayah kc ON kc.kode = ds.kode_induk
         WHERE s.id = {id}::uuid AND s.deleted_at IS NULL
           AND ({kabkota}::text IS NULL OR d.kode_kabkota = {kabkota})"
    )
    .select_one()
    .await
}

fn baca_kartu(baris: &AnyRow) -> laravel::Result<IsiKartu> {
    let jenis_kelamin: String = baris.try_get("jenis_kelamin")?;
    let tanggal_lahir: Option<Date> = baris.try_get("tanggal_lahir")?;
    Ok(IsiKartu {
        santri_id: baris.try_get("id")?,
        nomor: baris.try_get("nomor_santri")?,
        nama: baris.try_get("nama")?,
        jenis_kelamin: JenisKelamin::dari_kode(&jenis_kelamin)
            .ok_or_else(|| laravel::Error::msg("jenis kelamin santri tidak dikenal"))?,
        tempat_lahir: baris.try_get("tempat_lahir")?,
        tanggal_lahir: tanggal_lahir.map(ke_tanggal).transpose()?,
        pekerjaan: baris.try_get("pekerjaan")?,
        alamat: baca_alamat(baris)?,
        is_ada_foto: baris.try_get("ada_foto")?,
    })
}

fn baca_alamat(baris: &AnyRow) -> laravel::Result<AlamatKartu> {
    Ok(AlamatKartu {
        detail: baris.try_get("alamat_detail")?,
        rt: baris.try_get("rt")?,
        rw: baris.try_get("rw")?,
        desa: baris.try_get("nama_desa")?,
        kecamatan: baris.try_get("nama_kecamatan")?,
        kabkota: baris.try_get("nama_kabkota")?,
        provinsi: baris.try_get("nama_provinsi")?,
    })
}

/// QR berisi persis nomor santri (KRT-01), sebagai data URI SVG agar halaman tidak memuat apa pun
/// dari luar dan tidak butuh `v-html`.
pub fn qr_nomor_santri(nomor: &str) -> laravel::Result<String> {
    let kode =
        QrCode::new(nomor.as_bytes()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let gambar = kode
        .render::<svg::Color<'_>>()
        .min_dimensions(160, 160)
        .build();
    Ok(format!("data:image/svg+xml,{}", sandikan_uri(&gambar)))
}

/// Karakter yang tidak boleh mentah di data URI diganti persen-encoding.
fn sandikan_uri(teks: &str) -> String {
    teks.chars()
        .map(|huruf| match huruf {
            '%' => "%25".to_owned(),
            '#' => "%23".to_owned(),
            '<' => "%3C".to_owned(),
            '>' => "%3E".to_owned(),
            '"' => "%22".to_owned(),
            '\n' | '\r' => String::new(),
            lain => lain.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod krt_01_qr_nomor_santri {
        use super::*;

        #[test]
        fn berupa_data_uri_svg_tanpa_karakter_mentah() {
            let qr = qr_nomor_santri("2612133507001").unwrap();

            assert!(qr.starts_with("data:image/svg+xml,%3C"));
            assert!(!qr.contains(['<', '>', '"', '#']));
        }

        #[test]
        fn nomor_berbeda_menghasilkan_qr_berbeda() {
            let pertama = qr_nomor_santri("2612133507001").unwrap();
            let kedua = qr_nomor_santri("2612133507002").unwrap();

            assert_ne!(pertama, kedua);
        }
    }
}
