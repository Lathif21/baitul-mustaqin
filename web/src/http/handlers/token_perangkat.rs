//! AUTH-05, D-76: Admin mencabut token perangkat atau membuat token baru. Token baru hanya dibawa
//! flash sesi ke halaman rincian.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::akun::infrastructure::Pengguna;
use crate::http::handlers::perangkat::{KUNCI_TOKEN_BARU, galat_perangkat, kelola_oleh};

/// Perangkat dengan token dicabut berhenti sinkron sampai token baru dibuat.
pub async fn cabut(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (kelola, id) = (kelola_oleh(&pengguna), id.to_string());
    let hasil = db::transaction(async |_| Ok(kelola.cabut_token(&id).await)).await?;
    hasil.map_err(galat_perangkat)?;
    Ok(Redirect::to(format!("/perangkat/{id}")).with("status", "Token perangkat dicabut."))
}

pub async fn buat_baru(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (kelola, id) = (kelola_oleh(&pengguna), id.to_string());
    let hasil = db::transaction(async |_| Ok(kelola.buat_token_baru(&id).await)).await?;
    let token = hasil.map_err(galat_perangkat)?;
    Ok(Redirect::to(format!("/perangkat/{id}"))
        .with(
            "status",
            "Token baru dibuat; token lama tidak berlaku lagi. Salin tokennya sekarang.",
        )
        .with(KUNCI_TOKEN_BARU, token.teks().to_owned()))
}
