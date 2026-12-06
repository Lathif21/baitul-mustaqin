use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::akun::infrastructure::Pengguna;
use crate::http::handlers::akun_baru::password_baru;
use crate::http::handlers::kelola_akun::{baris_akun, galat_tanpa_pesan, kelola, ubah_oleh};

#[laravel::input]
#[validate(anyone)]
pub struct FormulirPassword {
    #[validate(
        required.message("Password wajib diisi."),
        confirmed.message("Konfirmasi password tidak sama.")
    )]
    password: Password,
}

/// AUTH-02: Admin mereset password; pengguna tidak wajib menggantinya lagi (D-51).
pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let akun = kelola()
        .temukan(&id.to_string())
        .await
        .map_err(galat_tanpa_pesan)?;
    Ok(inertia::render(
        "akun/ResetPassword",
        props! { "akun" => baris_akun(&akun) },
    ))
}

/// Password baru juga membuka kunci akun dan mengeluarkan sesi lain akun itu.
pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirPassword>,
) -> laravel::Result<Redirect> {
    let password = password_baru(&form.password)?;
    let ubah = ubah_oleh(&pengguna);
    let id = id.to_string();
    let hasil = db::transaction(async |_| Ok(ubah.reset_password(&id, &password).await)).await?;
    hasil.map_err(galat_tanpa_pesan)?;
    Ok(Redirect::to("/akun").with("status", "Password direset."))
}
