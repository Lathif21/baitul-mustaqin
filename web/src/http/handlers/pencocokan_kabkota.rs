//! IMP-03: antrean pencocokan kab/kota data lama. Admin memilih kab/kota per teks; keputusan
//! otomatis bisa dikoreksi. URL hanya berisi ID keputusan.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::impor::domain::{GagalPencocokan, KeputusanAdmin, Pencocokan};
use crate::features::impor::infrastructure::RepositoriPencocokanDatabase;
use crate::features::impor::use_cases::{
    DaftarPencocokan, HalamanPencocokan, LihatPencocokan, PutuskanPencocokan,
};
use crate::features::wilayah::domain::{Kabkota, KodeWilayah};
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;

const PESAN_KABKOTA: &str = "Pilih kab/kota dari daftar.";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirPencocokan {
    #[validate(required.message("Pilih kab/kota dari daftar."))]
    kode_kabkota: String,
}

pub async fn index() -> laravel::Result<Page> {
    let semua = DaftarPencocokan::new(RepositoriPencocokanDatabase)
        .jalankan()
        .await?;
    let semua: Vec<Value> = semua.iter().map(props_pencocokan).collect();
    Ok(inertia::render(
        "impor/Kabkota",
        props! { "pencocokan" => semua },
    ))
}

pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let halaman = LihatPencocokan::new(RepositoriPencocokanDatabase, RepositoriWilayahDatabase)
        .jalankan(&id.to_string())
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "impor/PilihKabkota",
        props_halaman(&halaman),
    ))
}

pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirPencocokan>,
) -> laravel::Result<Redirect> {
    let Ok(kode) = KodeWilayah::dari(&form.kode_kabkota) else {
        invalid!(kode_kabkota => PESAN_KABKOTA);
    };
    let putuskan = PutuskanPencocokan::new(RepositoriPencocokanDatabase, RepositoriWilayahDatabase);
    let keputusan = KeputusanAdmin {
        id: id.to_string(),
        kode,
        oleh: pengguna.id.to_string(),
    };
    match putuskan.jalankan(&keputusan).await {
        Ok(()) => Ok(Redirect::to("/impor/kabkota").with("status", "Kab/kota tersimpan.")),
        Err(GagalPencocokan::KabkotaTidakDikenal) => invalid!(kode_kabkota => PESAN_KABKOTA),
        Err(GagalPencocokan::TidakDitemukan) => Err(laravel::abort(404)),
        Err(galat @ GagalPencocokan::Penyimpanan(_)) => Err(galat.into()),
    }
}

fn props_pencocokan(pencocokan: &Pencocokan) -> Value {
    let kabkota = pencocokan
        .kabkota
        .as_ref()
        .map(|kabkota| json!({ "kode": kabkota.kode.nilai(), "nama": kabkota.nama }));
    json!({
        "id": pencocokan.id,
        "teks": pencocokan.teks,
        "kabkota": kabkota,
        "otomatis": pencocokan.is_otomatis,
        "jumlahBaris": pencocokan.jumlah_baris,
    })
}

/// Semua kab/kota dikelompokkan per provinsi, sesuai urutan dari repositori.
fn props_halaman(halaman: &HalamanPencocokan) -> Value {
    let mut provinsi: Vec<Value> = Vec::new();
    let mut nama_terakhir: Option<&str> = None;
    for kabkota in &halaman.semua_kabkota {
        if nama_terakhir != Some(kabkota.nama_provinsi.as_str()) {
            provinsi.push(json!({ "nama": kabkota.nama_provinsi, "kabkota": [] }));
            nama_terakhir = Some(&kabkota.nama_provinsi);
        }
        if let Some(Value::Array(isi)) = provinsi.last_mut().map(|satu| &mut satu["kabkota"]) {
            isi.push(props_kabkota(kabkota));
        }
    }
    let saran: Vec<Value> = halaman.saran.iter().map(props_kabkota).collect();
    json!({
        "pencocokan": props_pencocokan(&halaman.pencocokan),
        "saran": saran,
        "provinsi": provinsi,
    })
}

fn props_kabkota(kabkota: &Kabkota) -> Value {
    json!({
        "kode": kabkota.kode.nilai(),
        "nama": kabkota.nama,
        "namaProvinsi": kabkota.nama_provinsi,
    })
}
