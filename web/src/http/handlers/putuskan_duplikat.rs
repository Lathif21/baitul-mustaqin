//! SAN-07, OP-10, D-72: Admin menggabungkan calon duplikat atau menyatakannya bukan duplikat.
//! Rute ini di grup pusat (Admin saja, AUTH-04); URL hanya berisi ID pasangan.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::santri::domain::Dipertahankan;
use crate::features::santri::infrastructure::RepositoriCalonDuplikatDatabase;
use crate::features::santri::use_cases::{
    GagalPutuskanDuplikat, KeputusanGabung, PutuskanCalonDuplikat,
};
use crate::http::konteks::konteks_oleh;

const DAFTAR: &str = "/santri/duplikat";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirGabung {
    dipertahankan: String,
}

/// Perubahan santri dan lognya dalam satu transaksi; kembali ke daftar dengan pesan.
pub async fn gabung(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirGabung>,
) -> laravel::Result<Redirect> {
    let keputusan = KeputusanGabung {
        calon_id: id.to_string(),
        dipertahankan: dipertahankan_dari(&form.dipertahankan)?,
    };
    let konteks = konteks_oleh(&pengguna);
    let putuskan =
        PutuskanCalonDuplikat::new(RepositoriCalonDuplikatDatabase, RepositoriLogDatabase);
    let hasil =
        db::transaction(async |_| Ok(putuskan.gabungkan(&keputusan, &konteks).await?)).await;
    let gabungan = hasil.map_err(galat_keputusan)?;
    let pesan = "Santri digabung. Data santri lain dihapus dari daftar.";
    let profil = format!("/santri/{}", gabungan.dipertahankan_id);
    Ok(Redirect::to(profil).with("status", pesan))
}

pub async fn tolak(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (id, konteks) = (id.to_string(), konteks_oleh(&pengguna));
    let putuskan =
        PutuskanCalonDuplikat::new(RepositoriCalonDuplikatDatabase, RepositoriLogDatabase);
    let hasil = db::transaction(async |_| Ok(putuskan.tolak(&id, &konteks).await?)).await;
    hasil.map_err(galat_keputusan)?;
    Ok(Redirect::to(DAFTAR).with("status", "Pasangan ditandai bukan duplikat."))
}

fn dipertahankan_dari(pilihan: &str) -> laravel::Result<Dipertahankan> {
    match pilihan {
        "a" => Ok(Dipertahankan::SantriA),
        "b" => Ok(Dipertahankan::SantriB),
        _ => invalid!(dipertahankan => "Pilih santri yang dipertahankan."),
    }
}

/// Pasangan yang sudah diputuskan lebih dulu menjawab 404, sama seperti yang tidak ada.
fn galat_keputusan(galat: laravel::Error) -> laravel::Error {
    match galat.downcast_ref::<GagalPutuskanDuplikat>() {
        Some(GagalPutuskanDuplikat::TidakDitemukan) => laravel::abort(404),
        Some(GagalPutuskanDuplikat::TanpaPengguna | GagalPutuskanDuplikat::Penyimpanan(_))
        | None => galat,
    }
}
