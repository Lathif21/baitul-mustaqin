//! SAN-04, D-62: koreksi alamat mengubah domisili terkini tanpa riwayat baru.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::DomisiliTampil;
use crate::features::santri::use_cases::{IsianKoreksi, Pelaku};
use crate::features::wilayah::domain::KodeWilayah;
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::features::wilayah::use_cases::{PilihanWilayah, Terpilih};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::domisili_santri::{
    AlamatFormulir, galat_domisili, isian_domisili, pilihan_dari_header, profil_atau_404,
    props_santri, ubah_domisili,
};
use crate::http::handlers::santri_baru::props_wilayah;
use crate::http::konteks::konteks_oleh;

#[laravel::input]
#[validate(anyone)]
pub struct FormulirKoreksi {
    #[validate(required.message("Pilih desa/kelurahan domisili."))]
    kode_desa: String,
    alamat_detail: Option<String>,
    rt: Option<String>,
    rw: Option<String>,
}

/// Formulir terisi domisili terkini; pilihan wilayah mengikuti desa terkini sampai diubah lewat
/// header pilihan wilayah.
pub async fn create(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let profil = profil_atau_404(&id.to_string(), &cakupan).await?;
    let domisili = profil.domisili.as_ref();
    let desa = domisili.and_then(|d| d.kode_desa.as_ref());
    let terpilih = pilihan_dari_header(&request).unwrap_or_else(|| terpilih_desa(desa));
    let daftar = PilihanWilayah::new(RepositoriWilayahDatabase)
        .jalankan(&terpilih, &cakupan)
        .await?;
    Ok(inertia::render(
        "santri/KoreksiAlamat",
        props! {
            "santri" => props_santri(&profil),
            "isian" => domisili.map(props_isian),
            "wilayah" => props_wilayah(&daftar),
            "wilayahTetap" => cakupan.kode_kabkota().is_some(),
        },
    ))
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirKoreksi>,
) -> laravel::Result<Redirect> {
    let isian = IsianKoreksi {
        santri_id: id.to_string(),
        domisili: isian_domisili(AlamatFormulir {
            kode_desa: &form.kode_desa,
            alamat_detail: form.alamat_detail,
            rt: form.rt,
            rw: form.rw,
        })?,
    };
    let (cakupan, konteks) = (cakupan_untuk(&pengguna).await?, konteks_oleh(&pengguna));
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan: &cakupan,
    };
    let ubah = ubah_domisili();
    let hasil = db::transaction(async |_| Ok(ubah.koreksi(&isian, &pelaku).await?)).await;
    hasil.map_err(galat_domisili)?;
    Ok(Redirect::to(format!("/santri/{id}")).with("status", "Alamat dikoreksi."))
}

/// Saat formulir baru dibuka, pilihan wilayah mengikuti desa domisili terkini.
fn terpilih_desa(desa: Option<&KodeWilayah>) -> Terpilih {
    let kecamatan = desa.and_then(KodeWilayah::induk);
    let kabkota = kecamatan.as_ref().and_then(KodeWilayah::induk);
    Terpilih {
        provinsi: kabkota.as_ref().and_then(KodeWilayah::induk),
        kabkota,
        kecamatan,
    }
}

fn props_isian(domisili: &DomisiliTampil) -> Value {
    json!({
        "kodeDesa": domisili.kode_desa.as_ref().map(|kode| kode.nilai()),
        "alamat": domisili.alamat_detail,
        "rt": domisili.rt,
        "rw": domisili.rw,
    })
}
