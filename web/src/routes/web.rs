use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{akun, akun_baru, beranda, kelola_akun, log, reset_password};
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
            route.middleware(hanya_admin).group(rute_pusat);
        });

    route.fallback(async || laravel::abort(404));
}

/// Fitur pusat, khusus Admin (AUTH-04): kelola akun dan log sekarang; kamar, loker, kartu, impor,
/// laporan pusat, dan perangkat ditambahkan di sini. Rute santri tidak di sini: Admin dan DPD
/// memakainya dengan cakupan wilayah (D-55).
fn rute_pusat(route: &mut Router) {
    route.get("/akun", kelola_akun::index);
    route.get("/akun/buat", akun_baru::create);
    route.post("/akun", akun_baru::store);
    route.get("/akun/{akun}/password", reset_password::edit);
    route.put("/akun/{akun}/password", reset_password::update);
    route.post("/akun/{akun}/nonaktifkan", kelola_akun::nonaktifkan);
    route.post("/akun/{akun}/aktifkan", kelola_akun::aktifkan);
    route.get("/log", log::index);
}
