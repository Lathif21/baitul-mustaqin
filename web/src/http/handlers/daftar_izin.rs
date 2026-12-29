//! IZN-03: daftar izin dalam cakupan pengguna (DPD: wilayahnya, Admin: semua), terbaru dulu, bisa
//! disaring per status. Query string hanya berisi status dan nomor halaman.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::izin::domain::{BarisIzin, FilterIzin, HalamanIzin, Pembaca, StatusIzin};
use crate::features::izin::infrastructure::RepositoriIzinDatabase;
use crate::features::izin::use_cases::DaftarIzin;
use crate::http::cakupan::cakupan_untuk;
use crate::waktu::{ke_timestamp, sekarang};

/// Status yang tidak dikenal diabaikan.
#[laravel::query]
pub struct FilterHalamanIzin {
    status: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    halaman: u32,
}

pub async fn index(
    pengguna: Authenticated<Pengguna>,
    Query(filter): Query<FilterHalamanIzin>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let filter = FilterIzin {
        status: filter.status.as_deref().and_then(StatusIzin::dari_kode),
        halaman: filter.halaman,
    };
    let halaman = DaftarIzin::new(RepositoriIzinDatabase)
        .jalankan(
            &filter,
            &Pembaca {
                cakupan: &cakupan,
                sekarang: sekarang(),
            },
        )
        .await?;
    Ok(inertia::render(
        "izin/Daftar",
        props! { "daftar" => props_daftar(&halaman, &filter)? },
    ))
}

fn props_daftar(halaman: &HalamanIzin, filter: &FilterIzin) -> laravel::Result<Value> {
    let izin = halaman.izin.iter().map(props_baris);
    Ok(json!({
        "izin": izin.collect::<laravel::Result<Vec<_>>>()?,
        "halaman": filter.halaman,
        "adaBerikutnya": halaman.ada_berikutnya,
        "status": filter.status.map(StatusIzin::kode),
    }))
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_baris(baris: &BarisIzin) -> laravel::Result<Value> {
    Ok(json!({
        "id": baris.id,
        "santriId": baris.santri_id,
        "nomor": baris.nomor_santri,
        "nama": baris.nama_santri,
        "kabkota": baris.nama_kabkota,
        "diterbitkanAt": ke_timestamp(baris.diterbitkan_at)?.to_string(),
        "kedaluwarsaAt": ke_timestamp(baris.kedaluwarsa_at)?.to_string(),
        "status": baris.status.kode(),
        "penerbit": baris.penerbit,
    }))
}
