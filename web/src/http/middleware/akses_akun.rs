use laravel::auth::{Auth, Authenticated};
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::features::akun::infrastructure::Pengguna;

/// Akun yang dinonaktifkan Admin langsung keluar dari sesi web yang sedang berjalan (AUTH-02).
#[middleware]
pub async fn hanya_akun_aktif(
    auth: Auth<Pengguna>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let pengguna = auth.user().await?;
    if pengguna.is_some_and(|pengguna| !pengguna.aktif) {
        auth.logout().await?;
        return Ok(Redirect::to("/masuk").into_response());
    }
    Ok(next.run(request).await)
}

/// Halaman pusat hanya untuk Admin (AUTH-02, AUTH-04).
#[middleware]
pub async fn hanya_admin(
    pengguna: Authenticated<Pengguna>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !pengguna.is_admin() {
        laravel::abort!(403);
    }
    Ok(next.run(request).await)
}
