use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::features::akun::domain::Username;
use crate::features::akun::infrastructure::{
    KredensialFormulir, Pengguna, RepositoriKunciDatabase,
};
use crate::features::akun::use_cases::{GagalMasuk, Masuk};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::handlers::beranda;
use crate::http::konteks::konteks_tamu;

const PESAN_KREDENSIAL_SALAH: &str = "Username atau password salah.";
const PESAN_TERKUNCI: &str = "Terlalu banyak percobaan gagal. Coba lagi dalam 15 menit.";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirMasuk {
    #[validate(required.message("Username wajib diisi."))]
    username: String,
    #[validate(required.message("Password wajib diisi."))]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_masuk() -> Page {
    inertia::render("akun/Masuk", props! {})
}

/// AUTH-01: satu pesan untuk username atau password yang salah; kunci akun mengikuti OP-08.
/// Percobaan, penghitung gagal, dan entri log tersimpan dalam satu transaksi (LOG-01).
pub async fn masuk(
    auth: Auth<Pengguna>,
    Valid(form): Valid<FormulirMasuk>,
) -> laravel::Result<Redirect> {
    let Ok(username) = Username::dari(&form.username) else {
        invalid!(username => PESAN_KREDENSIAL_SALAH);
    };
    let kredensial = KredensialFormulir {
        auth: &auth,
        password: &form.password,
    };
    let masuk = Masuk::new(kredensial, RepositoriKunciDatabase, RepositoriLogDatabase);
    let konteks = konteks_tamu();
    let hasil = db::transaction(async |_| Ok(masuk.jalankan(&username, &konteks).await)).await?;
    match hasil {
        Ok(pengguna) => auth.login(&pengguna).await?,
        Err(GagalMasuk::KredensialSalah) => invalid!(username => PESAN_KREDENSIAL_SALAH),
        Err(GagalMasuk::Terkunci) => invalid!(username => PESAN_TERKUNCI),
        Err(galat @ GagalMasuk::Penyimpanan(_)) => return Err(galat.into()),
    };
    Ok(Redirect::intended(beranda::show, ()))
}

pub async fn keluar(auth: Auth<Pengguna>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/masuk"))
}
