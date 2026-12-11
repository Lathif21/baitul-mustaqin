//! SAN-06, D-63: daftar santri dalam cakupan pengguna (D-55), bisa disaring yang kedatangan
//! sebelumnya belum diisi. Query string hanya berisi filter dan nomor halaman, bukan data pribadi.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{BarisDaftar, FilterDaftar, HalamanDaftar};
use crate::features::santri::infrastructure::RepositoriSantriDatabase;
use crate::features::santri::use_cases::DaftarSantri;
use crate::http::cakupan::cakupan_untuk;

#[laravel::query]
pub struct FilterDaftarSantri {
    #[default]
    belum_diisi: bool,
    #[default = 1]
    #[validate(min_value(1))]
    halaman: u32,
}

pub async fn index(
    pengguna: Authenticated<Pengguna>,
    Query(filter): Query<FilterDaftarSantri>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let filter = FilterDaftar {
        is_belum_diisi_saja: filter.belum_diisi,
        halaman: filter.halaman,
    };
    let halaman = DaftarSantri::new(RepositoriSantriDatabase)
        .jalankan(&filter, &cakupan)
        .await?;
    Ok(inertia::render(
        "santri/Daftar",
        props! { "daftar" => props_daftar(&halaman, &filter) },
    ))
}

fn props_daftar(halaman: &HalamanDaftar, filter: &FilterDaftar) -> Value {
    json!({
        "santri": halaman.santri.iter().map(props_baris).collect::<Vec<_>>(),
        "halaman": filter.halaman,
        "adaBerikutnya": halaman.ada_berikutnya,
        "belumDiisiSaja": filter.is_belum_diisi_saja,
    })
}

fn props_baris(baris: &BarisDaftar) -> Value {
    let santri = &baris.santri;
    json!({
        "id": santri.id,
        "nomor": santri.nomor,
        "nama": santri.nama,
        "kabkota": santri.nama_kabkota,
        "sebelumnya": baris.sebelumnya,
    })
}
