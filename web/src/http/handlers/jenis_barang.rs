//! D-77: Admin melihat, menambah, dan mengganti nama jenis barang titipan. Tidak ada hapus.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::penitipan::domain::{GagalSimpanJenisBarang, RingkasanJenisBarang};
use crate::features::penitipan::infrastructure::RepositoriJenisBarangDatabase;
use crate::features::penitipan::use_cases::{KelolaJenisBarang, LihatJenisBarang};
use crate::http::konteks::konteks_oleh;

#[laravel::input]
#[validate(anyone)]
pub struct FormulirJenisBarang {
    #[validate(
        required.message("Nama jenis barang wajib diisi."),
        max_length(50).message("Nama jenis barang paling panjang 50 karakter.")
    )]
    nama: String,
}

type KelolaJenisBarangDatabase =
    KelolaJenisBarang<RepositoriJenisBarangDatabase, RepositoriLogDatabase>;

fn kelola_oleh(pengguna: &Pengguna) -> KelolaJenisBarangDatabase {
    KelolaJenisBarang::new(
        RepositoriJenisBarangDatabase,
        RepositoriLogDatabase,
        konteks_oleh(pengguna),
    )
}

pub async fn index() -> laravel::Result<Page> {
    let jenis = LihatJenisBarang::new(RepositoriJenisBarangDatabase)
        .daftar()
        .await?;
    let baris: Vec<Value> = jenis.iter().map(props_jenis).collect();
    Ok(inertia::render(
        "jenis-barang/Daftar",
        props! { "jenisBarang" => baris },
    ))
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Valid(form): Valid<FormulirJenisBarang>,
) -> laravel::Result<Redirect> {
    let (kelola, nama) = (kelola_oleh(&pengguna), nama_rapi(&form)?);
    let hasil = db::transaction(async |_| Ok(kelola.buat(&nama).await.map(drop))).await?;
    sesudah_simpan(hasil, "Jenis barang ditambahkan.")
}

pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let hasil = LihatJenisBarang::new(RepositoriJenisBarangDatabase)
        .temukan(&id.to_string())
        .await;
    let jenis = props_jenis(&hasil.map_err(galat_tanpa_pesan)?);
    Ok(inertia::render(
        "jenis-barang/Ubah",
        props! { "jenisBarang" => jenis },
    ))
}

pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirJenisBarang>,
) -> laravel::Result<Redirect> {
    let (kelola, nama, id) = (kelola_oleh(&pengguna), nama_rapi(&form)?, id.to_string());
    let hasil = db::transaction(async |_| Ok(kelola.ganti_nama(&id, &nama).await)).await?;
    sesudah_simpan(hasil, "Nama jenis barang diubah.")
}

fn nama_rapi(form: &FormulirJenisBarang) -> laravel::Result<String> {
    let nama = form.nama.trim();
    if nama.is_empty() {
        invalid!(nama => "Nama jenis barang wajib diisi.");
    }
    Ok(nama.to_owned())
}

fn sesudah_simpan(
    hasil: Result<(), GagalSimpanJenisBarang>,
    pesan: &str,
) -> laravel::Result<Redirect> {
    match hasil {
        Ok(()) => Ok(Redirect::to("/jenis-barang").with("status", pesan)),
        Err(GagalSimpanJenisBarang::NamaSudahAda) => {
            invalid!(nama => "Nama jenis barang sudah dipakai.")
        }
        Err(galat) => Err(galat_tanpa_pesan(galat)),
    }
}

/// Jenis barang yang tidak ada menjadi 404; kegagalan lain menjadi 500.
fn galat_tanpa_pesan(galat: GagalSimpanJenisBarang) -> laravel::Error {
    match galat {
        GagalSimpanJenisBarang::TidakDitemukan => laravel::abort(404),
        GagalSimpanJenisBarang::NamaSudahAda | GagalSimpanJenisBarang::Penyimpanan(_) => {
            galat.into()
        }
    }
}

fn props_jenis(jenis: &RingkasanJenisBarang) -> Value {
    json!({ "id": jenis.id, "nama": jenis.nama })
}
