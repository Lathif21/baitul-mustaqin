use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{akun, akun_baru, beranda, kelola_akun, reset_password};
use crate::http::middleware::{hanya_admin, hanya_akun_aktif};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/masuk", akun::show_masuk);
        route.post("/masuk", akun::masuk);
    });

    route
        .middleware((Authenticate, hanya_akun_aktif))
        .group(|route| {
            route.get("/", beranda::show);
            route.post("/keluar", akun::keluar);
            route.middleware(hanya_admin).group(akun_admin);
        });

    route.fallback(async || laravel::abort(404));
}

/// Kelola akun, khusus Admin (AUTH-02).
fn akun_admin(route: &mut Router) {
    route.get("/akun", kelola_akun::index);
    route.get("/akun/buat", akun_baru::create);
    route.post("/akun", akun_baru::store);
    route.get("/akun/{akun}/password", reset_password::edit);
    route.put("/akun/{akun}/password", reset_password::update);
    route.post("/akun/{akun}/nonaktifkan", kelola_akun::nonaktifkan);
    route.post("/akun/{akun}/aktifkan", kelola_akun::aktifkan);
}
