//! TTP-05, D-77: Admin melihat loker putra dan putri dan menambah loker dengan nomor berikutnya.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::penitipan::domain::{GagalTambahLoker, RingkasanLoker};
use crate::features::penitipan::infrastructure::RepositoriLokerDatabase;
use crate::features::penitipan::use_cases::{LihatLoker, TambahLoker};
use crate::features::santri::domain::JenisKelamin;
use crate::http::konteks::konteks_oleh;

#[laravel::input]
#[validate(anyone)]
pub struct FormulirLoker {
    #[validate(
        required.message("Pilih loker putra atau putri."),
        one_of("L", "P").message("Pilih loker putra atau putri.")
    )]
    jenis_kelamin: String,
}

pub async fn index() -> laravel::Result<Page> {
    let loker = LihatLoker::new(RepositoriLokerDatabase).daftar().await?;
    let baris: Vec<Value> = loker.iter().map(props_loker).collect();
    Ok(inertia::render("loker/Daftar", props! { "loker" => baris }))
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Valid(form): Valid<FormulirLoker>,
) -> laravel::Result<Redirect> {
    let Some(jenis_kelamin) = JenisKelamin::dari_kode(&form.jenis_kelamin) else {
        invalid!(jenis_kelamin => "Pilih loker putra atau putri.");
    };
    let tambah = TambahLoker::new(
        RepositoriLokerDatabase,
        RepositoriLogDatabase,
        konteks_oleh(&pengguna),
    );
    let hasil = db::transaction(async |_| Ok(tambah.tambah(jenis_kelamin).await)).await?;
    match hasil {
        Ok(kode) => Ok(Redirect::back().with("status", format!("Loker {kode} ditambahkan."))),
        Err(GagalTambahLoker::KodeSudahAda) => {
            let pesan = "Loker lain baru saja ditambahkan. Coba lagi.";
            Ok(Redirect::back().with("galat", pesan))
        }
        Err(galat @ GagalTambahLoker::Penyimpanan(_)) => Err(galat.into()),
    }
}

fn props_loker(loker: &RingkasanLoker) -> Value {
    json!({
        "id": loker.id,
        "kode": loker.kode,
        "jenisKelamin": loker.jenis_kelamin.kode(),
        "penitipanAktif": loker.penitipan_aktif,
    })
}
