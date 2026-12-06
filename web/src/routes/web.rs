use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{akun, beranda};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/masuk", akun::show_masuk);
        route.post("/masuk", akun::masuk);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", beranda::show);
        route.post("/keluar", akun::keluar);
    });

    route.fallback(async || laravel::abort(404));
}
