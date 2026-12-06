use laravel::prelude::*;

use crate::http::handlers::beranda;

pub fn routes(route: &mut Router) {
    route.get("/", beranda::show);

    route.fallback(async || laravel::abort(404));
}
