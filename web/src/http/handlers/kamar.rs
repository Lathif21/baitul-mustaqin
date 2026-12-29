//! KMR-01, D-77: Admin mengelola master kamar. Kamar tidak dihapus, hanya dinonaktifkan.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::kamar::domain::{DataKamar, GagalSimpanKamar, RingkasanKamar};
use crate::features::kamar::infrastructure::RepositoriKamarDatabase;
use crate::features::kamar::use_cases::{KelolaKamar, LihatKamar};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::santri::domain::JenisKelamin;
use crate::http::konteks::konteks_oleh;

#[laravel::input]
#[validate(anyone)]
pub struct FormulirKamar {
    #[validate(
        required.message("Nomor kamar wajib diisi."),
        max_length(20).message("Nomor kamar paling panjang 20 karakter.")
    )]
    nomor: String,
    #[validate(
        required.message("Pilih putra atau putri."),
        one_of("L", "P").message("Pilih putra atau putri.")
    )]
    jenis_kelamin: String,
}

type KelolaKamarDatabase = KelolaKamar<RepositoriKamarDatabase, RepositoriLogDatabase>;

fn kelola_oleh(pengguna: &Pengguna) -> KelolaKamarDatabase {
    KelolaKamar::new(
        RepositoriKamarDatabase,
        RepositoriLogDatabase,
        konteks_oleh(pengguna),
    )
}

pub async fn index() -> laravel::Result<Page> {
    let kamar = LihatKamar::new(RepositoriKamarDatabase).daftar().await?;
    let baris: Vec<Value> = kamar.iter().map(props_kamar).collect();
    Ok(inertia::render("kamar/Daftar", props! { "kamar" => baris }))
}

pub async fn create() -> Page {
    inertia::render("kamar/Formulir", props! { "kamar" => Value::Null })
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Valid(form): Valid<FormulirKamar>,
) -> laravel::Result<Redirect> {
    let (kelola, data) = (kelola_oleh(&pengguna), data_kamar(&form)?);
    let hasil = db::transaction(async |_| Ok(kelola.buat(&data).await.map(drop))).await?;
    sesudah_simpan(hasil, "Kamar ditambahkan.")
}

pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let hasil = LihatKamar::new(RepositoriKamarDatabase)
        .temukan(&id.to_string())
        .await;
    let kamar = hasil.map_err(galat_tanpa_pesan)?;
    let kamar = props_kamar(&kamar);
    Ok(inertia::render(
        "kamar/Formulir",
        props! { "kamar" => kamar },
    ))
}

pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirKamar>,
) -> laravel::Result<Redirect> {
    let (kelola, data, id) = (kelola_oleh(&pengguna), data_kamar(&form)?, id.to_string());
    let hasil = db::transaction(async |_| Ok(kelola.ubah(&id, &data).await)).await?;
    sesudah_simpan(hasil, "Kamar diubah.")
}

pub async fn nonaktifkan(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (kelola, id) = (kelola_oleh(&pengguna), id.to_string());
    let hasil = db::transaction(async |_| Ok(kelola.nonaktifkan(&id).await)).await?;
    hasil.map_err(galat_tanpa_pesan)?;
    Ok(Redirect::back().with("status", "Kamar dinonaktifkan."))
}

pub async fn aktifkan(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (kelola, id) = (kelola_oleh(&pengguna), id.to_string());
    let hasil = db::transaction(async |_| Ok(kelola.aktifkan(&id).await)).await?;
    hasil.map_err(galat_tanpa_pesan)?;
    Ok(Redirect::back().with("status", "Kamar diaktifkan."))
}

fn data_kamar(form: &FormulirKamar) -> laravel::Result<DataKamar> {
    let nomor = form.nomor.trim();
    let jenis_kelamin = JenisKelamin::dari_kode(&form.jenis_kelamin);
    let Some(jenis_kelamin) = jenis_kelamin else {
        invalid!(jenis_kelamin => "Pilih putra atau putri.");
    };
    if nomor.is_empty() {
        invalid!(nomor => "Nomor kamar wajib diisi.");
    }
    Ok(DataKamar {
        nomor: nomor.to_owned(),
        jenis_kelamin,
    })
}

fn sesudah_simpan(hasil: Result<(), GagalSimpanKamar>, pesan: &str) -> laravel::Result<Redirect> {
    match hasil {
        Ok(()) => Ok(Redirect::to("/kamar").with("status", pesan)),
        Err(GagalSimpanKamar::NomorSudahAda) => invalid!(nomor => "Nomor kamar sudah dipakai."),
        Err(galat) => Err(galat_tanpa_pesan(galat)),
    }
}

/// Kamar yang tidak ada menjadi 404; kegagalan lain menjadi 500.
fn galat_tanpa_pesan(galat: GagalSimpanKamar) -> laravel::Error {
    match galat {
        GagalSimpanKamar::TidakDitemukan => laravel::abort(404),
        GagalSimpanKamar::NomorSudahAda | GagalSimpanKamar::Penyimpanan(_) => galat.into(),
    }
}

fn props_kamar(kamar: &RingkasanKamar) -> Value {
    json!({
        "id": kamar.id,
        "nomor": kamar.nomor,
        "jenisKelamin": kamar.jenis_kelamin.kode(),
        "aktif": kamar.is_aktif,
    })
}
