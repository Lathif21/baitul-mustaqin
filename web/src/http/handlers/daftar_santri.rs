//! SAN-06, D-63, D-68: daftar santri dalam cakupan pengguna (D-55), bisa disaring yang kedatangan
//! sebelumnya belum diisi atau yang datanya belum lengkap. Query string hanya berisi filter dan
//! nomor halaman, bukan data pribadi.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{BarisDaftar, FilterDaftar, HalamanDaftar, SaringanDaftar};
use crate::features::santri::infrastructure::RepositoriSantriDatabase;
use crate::features::santri::use_cases::DaftarSantri;
use crate::http::cakupan::cakupan_untuk;

#[laravel::query]
pub struct FilterDaftarSantri {
    #[default]
    belum_diisi: bool,
    #[default]
    belum_lengkap: bool,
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
        saringan: saringan(&filter),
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

/// "Belum lengkap" sudah memuat "belum diisi", jadi ia didahulukan bila keduanya diminta.
fn saringan(filter: &FilterDaftarSantri) -> SaringanDaftar {
    match (filter.belum_lengkap, filter.belum_diisi) {
        (true, _) => SaringanDaftar::BelumLengkap,
        (false, true) => SaringanDaftar::KedatanganBelumDiisi,
        (false, false) => SaringanDaftar::Semua,
    }
}

fn props_daftar(halaman: &HalamanDaftar, filter: &FilterDaftar) -> Value {
    json!({
        "santri": halaman.santri.iter().map(props_baris).collect::<Vec<_>>(),
        "halaman": filter.halaman,
        "adaBerikutnya": halaman.ada_berikutnya,
        "saringan": filter.saringan.kode(),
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
