//! SAN-07, D-72: daftar calon duplikat dan halaman perbandingan satu pasangan. Admin dan DPD
//! memakainya dengan cakupan wilayah (D-55); DPD hanya melihat pasangan yang kedua santrinya di
//! wilayahnya, dan hanya Admin yang memutuskan. Props tanpa NIK: alasan sudah menyebut "NIK sama".

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{CalonDuplikat, RingkasanSantri};
use crate::features::santri::infrastructure::RepositoriCalonDuplikatDatabase;
use crate::features::santri::use_cases::LihatCalonDuplikat;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;

pub async fn index(pengguna: Authenticated<Pengguna>) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let daftar = LihatCalonDuplikat::new(RepositoriCalonDuplikatDatabase)
        .daftar(&cakupan)
        .await?;
    Ok(inertia::render(
        "santri/Duplikat",
        props! { "pasangan" => daftar.iter().map(props_baris).collect::<Vec<_>>() },
    ))
}

/// Pasangan yang tidak ada, di luar cakupan, atau sudah diputuskan menjawab 404.
pub async fn show(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let pasangan = LihatCalonDuplikat::new(RepositoriCalonDuplikatDatabase)
        .satu(&id.to_string(), &cakupan)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "santri/DuplikatTinjau",
        props! {
            "pasangan" => props_pasangan(&pasangan),
            "bolehMemutuskan" => pengguna.is_admin(),
        },
    ))
}

/// Daftar hanya menampilkan nama dan nomor; data lain ada di halaman perbandingan.
fn props_baris(pasangan: &CalonDuplikat) -> Value {
    let ringkas = |santri: &RingkasanSantri| json!({ "nama": santri.nama, "nomor": santri.nomor });
    json!({
        "id": pasangan.id,
        "alasan": pasangan.alasan.kode(),
        "santriA": ringkas(&pasangan.santri_a),
        "santriB": ringkas(&pasangan.santri_b),
    })
}

fn props_pasangan(pasangan: &CalonDuplikat) -> Value {
    json!({
        "id": pasangan.id,
        "alasan": pasangan.alasan.kode(),
        "santriA": props_santri(&pasangan.santri_a),
        "santriB": props_santri(&pasangan.santri_b),
    })
}

fn props_santri(santri: &RingkasanSantri) -> Value {
    json!({
        "id": santri.id,
        "nomor": santri.nomor,
        "nama": santri.nama,
        "jenisKelamin": santri.jenis_kelamin.kode(),
        "tanggalLahir": santri.tanggal_lahir.map(iso),
        "kabkota": santri.nama_kabkota,
    })
}
