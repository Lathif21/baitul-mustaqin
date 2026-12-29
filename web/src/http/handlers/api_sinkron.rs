//! API pos (OFF-01, OFF-03, D-78): tarik data per tabel dengan cursor, satu santri yang di-scan,
//! dan fotonya. Semua rute di belakang token perangkat; URL hanya membawa nama tabel, cursor
//! (waktu dan UUID), dan UUID santri.

use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::sinkron::domain::{Cursor, TabelTarik};
use crate::features::sinkron::infrastructure::SumberTarikDatabase;
use crate::features::sinkron::use_cases::TarikData;
use crate::waktu::sekarang;

#[laravel::query]
pub struct FilterTarik {
    cursor: Option<String>,
}

pub async fn tarik(
    Params(tabel): Params<String>,
    Query(filter): Query<FilterTarik>,
) -> laravel::Result<Response> {
    let Some(tabel) = TabelTarik::dari_nama(&tabel) else {
        return Err(laravel::abort(404));
    };
    let teks = filter.cursor.filter(|teks| !teks.is_empty());
    let Ok(cursor) = teks.as_deref().map(Cursor::dari_teks).transpose() else {
        return Ok(cursor_tidak_sah());
    };
    let tarik = TarikData::new(SumberTarikDatabase, sekarang());
    let halaman = tarik.halaman(tabel, cursor).await?;
    let isi = json!({
        "data": objek_json(&halaman.baris)?,
        "cursor": halaman.cursor.map(|cursor| cursor.teks()),
        "selesai": halaman.is_selesai,
    });
    Ok(Json(isi).into_response())
}

/// Santri yang di-scan saat online; santri yang tidak ada atau dihapus menjadi 404.
pub async fn santri(Params(id): Params<Uuid>) -> laravel::Result<Json<Value>> {
    let tarik = TarikData::new(SumberTarikDatabase, sekarang());
    let Some(santri) = tarik.santri(&id.to_string()).await? else {
        return Err(laravel::abort(404));
    };
    Ok(Json(json!({
        "santri": serde_json::from_str::<Value>(&santri.santri)?,
        "izin": objek_json(&santri.izin)?,
        "kedatangan": objek_json(&santri.kedatangan)?,
        "penitipan": objek_json(&santri.penitipan)?,
    })))
}

/// PRIV-06: foto hanya untuk santri dengan izin aktif atau kedatangan aktif; selain itu 404.
pub async fn foto(Params(id): Params<Uuid>) -> laravel::Result<FileResponse> {
    let tarik = TarikData::new(SumberTarikDatabase, sekarang());
    let Some(path) = tarik.foto_santri(&id.to_string()).await? else {
        return Err(laravel::abort(404));
    };
    storage::response(&path)
}

fn objek_json(baris: &[String]) -> laravel::Result<Vec<Value>> {
    let objek = baris.iter().map(|satu| serde_json::from_str(satu));
    Ok(objek.collect::<Result<_, _>>()?)
}

fn cursor_tidak_sah() -> Response {
    let isi = json!({
        "kode": "cursor_tidak_sah",
        "pesan": "Cursor tarik data tidak sah. Tarik ulang dari awal.",
    });
    (StatusCode::UNPROCESSABLE_ENTITY, Json(isi)).into_response()
}
