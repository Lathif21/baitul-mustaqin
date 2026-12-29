//! API pos (AUTH-06, D-93): login online Admin dari perangkat terdaftar. Aturannya sama dengan
//! login web (OP-08, D-53): kunci per username dan satu pesan untuk semua kegagalan. Tidak ada
//! sesi; perangkat menyimpan ID pengguna untuk aksinya dan hash untuk login offline (OP-13).

use laravel::db;
use laravel::hash::Password;
use laravel::http::Request;
use laravel::prelude::*;
use serde_json::json;

use crate::bersama::KodeKesalahan;
use crate::features::akun::domain::{PerangkatPos, Username};
use crate::features::akun::infrastructure::{
    AdminPos, KredensialAdminPos, RepositoriKunciDatabase,
};
use crate::features::akun::use_cases::{GagalMasuk, Masuk};
use crate::features::log::domain::KonteksAksi;
use crate::features::log::infrastructure::RepositoriLogDatabase;

const PESAN_KREDENSIAL_SALAH: &str = "Username atau password salah.";
const PESAN_TERKUNCI: &str = "Terlalu banyak percobaan gagal. Coba lagi dalam 15 menit.";

#[laravel::input]
#[validate(anyone)]
pub struct IsianMasukPos {
    #[validate(required.message("Username wajib diisi."))]
    username: String,
    #[validate(required.message("Password wajib diisi."))]
    password: Password,
}

/// `Request` sekaligus memegang perangkat dari middleware token dan isian JSON-nya.
pub async fn masuk(request: Request) -> laravel::Result<Response> {
    let Some(perangkat) = request.extension::<PerangkatPos>() else {
        return Err(laravel::abort(401));
    };
    let isian: IsianMasukPos = request.validate().await?;
    let Ok(username) = Username::dari(&isian.username) else {
        return Ok(ditolak(&GagalMasuk::KredensialSalah));
    };
    let kredensial = KredensialAdminPos {
        password: &isian.password,
    };
    let masuk = Masuk::new(kredensial, RepositoriKunciDatabase, RepositoriLogDatabase);
    let konteks = KonteksAksi::tamu_pos(crate::waktu::sekarang(), &perangkat.id);
    let hasil = db::transaction(async |_| Ok(masuk.jalankan(&username, &konteks).await)).await?;
    jawaban(hasil)
}

fn jawaban(hasil: Result<AdminPos, GagalMasuk>) -> laravel::Result<Response> {
    match hasil {
        Ok(AdminPos(admin)) => Ok(Json(json!({
            "pengguna_id": admin.id.to_string(),
            "nama_tampilan": admin.nama_tampilan,
        }))
        .into_response()),
        Err(galat @ GagalMasuk::Penyimpanan(_)) => Err(galat.into()),
        Err(galat) => Ok(ditolak(&galat)),
    }
}

/// 422 dengan kode stabil; HTTP menyatakan transport, isi menyatakan aturannya.
fn ditolak(galat: &GagalMasuk) -> Response {
    let pesan = match galat {
        GagalMasuk::Terkunci => PESAN_TERKUNCI,
        GagalMasuk::KredensialSalah | GagalMasuk::Penyimpanan(_) => PESAN_KREDENSIAL_SALAH,
    };
    let isi = json!({ "kode": galat.kode(), "pesan": pesan });
    (StatusCode::UNPROCESSABLE_ENTITY, Json(isi)).into_response()
}
