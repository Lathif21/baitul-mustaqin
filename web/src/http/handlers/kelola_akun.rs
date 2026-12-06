use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::domain::RingkasanAkun;
use crate::features::akun::infrastructure::{Pengguna, RepositoriPenggunaDatabase};
use crate::features::akun::use_cases::{GagalKelolaAkun, KelolaAkun, UbahAkun};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::konteks::konteks_oleh;

pub fn kelola() -> KelolaAkun<RepositoriPenggunaDatabase> {
    KelolaAkun::new(RepositoriPenggunaDatabase)
}

/// Perubahan akun atas nama Admin yang login; dicatat di log (LOG-01).
pub fn ubah_oleh(
    pengguna: &Pengguna,
) -> UbahAkun<RepositoriPenggunaDatabase, RepositoriLogDatabase> {
    UbahAkun::new(
        RepositoriPenggunaDatabase,
        RepositoriLogDatabase,
        konteks_oleh(pengguna),
    )
}

/// AUTH-02: daftar akun Admin dan DPD.
pub async fn index(pengguna: Authenticated<Pengguna>) -> laravel::Result<Page> {
    let akun = kelola().daftar().await?;
    Ok(inertia::render(
        "akun/Daftar",
        props! {
            "akun" => akun.iter().map(baris_akun).collect::<Vec<_>>(),
            "penggunaId" => pengguna.id.to_string(),
        },
    ))
}

pub fn baris_akun(akun: &RingkasanAkun) -> Value {
    json!({
        "id": akun.id,
        "username": akun.username,
        "namaTampilan": akun.nama_tampilan,
        "role": akun.role,
        "namaDpd": akun.nama_dpd,
        "aktif": akun.aktif,
    })
}

pub async fn nonaktifkan(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let ubah = ubah_oleh(&pengguna);
    let id = id.to_string();
    let hasil = db::transaction(async |_| Ok(ubah.nonaktifkan(&id).await)).await?;
    kembali_dengan_pesan(hasil, "Akun dinonaktifkan.")
}

pub async fn aktifkan(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let ubah = ubah_oleh(&pengguna);
    let id = id.to_string();
    let hasil = db::transaction(async |_| Ok(ubah.aktifkan(&id).await)).await?;
    kembali_dengan_pesan(hasil, "Akun diaktifkan.")
}

fn kembali_dengan_pesan(
    hasil: Result<(), GagalKelolaAkun>,
    pesan: &str,
) -> laravel::Result<Redirect> {
    let galat = match hasil {
        Ok(()) => return Ok(Redirect::back().with("status", pesan)),
        Err(GagalKelolaAkun::NonaktifkanDiriSendiri) => {
            "Anda tidak bisa menonaktifkan akun sendiri."
        }
        Err(GagalKelolaAkun::AdminAktifTerakhir) => {
            "Admin aktif terakhir tidak bisa dinonaktifkan."
        }
        Err(galat @ (GagalKelolaAkun::TidakDitemukan | GagalKelolaAkun::Penyimpanan(_))) => {
            return Err(galat_tanpa_pesan(galat));
        }
    };
    Ok(Redirect::back().with("galat", galat))
}

/// Akun yang tidak ada menjadi 404; kegagalan penyimpanan menjadi 500.
pub fn galat_tanpa_pesan(galat: GagalKelolaAkun) -> laravel::Error {
    match galat {
        GagalKelolaAkun::TidakDitemukan => laravel::abort(404),
        GagalKelolaAkun::NonaktifkanDiriSendiri
        | GagalKelolaAkun::AdminAktifTerakhir
        | GagalKelolaAkun::Penyimpanan(_) => galat.into(),
    }
}
