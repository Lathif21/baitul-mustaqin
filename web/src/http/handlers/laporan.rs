//! Halaman laporan (LAP-01 s.d. LAP-03, D-88). Admin melihat semua laporan; DPD hanya Laporan
//! Daerah untuk kab/kotanya sendiri (AUTH-03, AUTH-04).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::bersama::Tanggal;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::laporan::domain::iso;
use crate::features::wilayah::domain::Kabkota;
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::features::wilayah::use_cases::DaftarKabkota;
use crate::http::cakupan::cakupan_untuk;
use crate::waktu::sekarang;

pub async fn index(pengguna: Authenticated<Pengguna>) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let semua = DaftarKabkota::new(RepositoriWilayahDatabase)
        .jalankan()
        .await?;
    let kabkota: Vec<Value> = semua
        .iter()
        .filter(|satu| cakupan.is_mencakup(&satu.kode))
        .map(props_kabkota)
        .collect();
    Ok(inertia::render(
        "laporan/Index",
        props! {
            "kabkota" => kabkota,
            "kabkotaTetap" => matches!(cakupan, CakupanWilayah::Kabkota(_)),
            "hariIni" => iso(Tanggal::wib_pada(sekarang())),
        },
    ))
}

fn props_kabkota(kabkota: &Kabkota) -> Value {
    json!({ "kode": kabkota.kode.nilai(), "nama": kabkota.nama, "kelompok": kabkota.nama_provinsi })
}
