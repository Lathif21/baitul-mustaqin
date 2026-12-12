//! API khusus aplikasi pos di `/api/pos/` (D-76). Setiap rute memakai token perangkat;
//! tidak ada sesi web di sini.

use laravel::prelude::*;

use crate::http::handlers::api_perangkat;
use crate::http::middleware::wajib_token_perangkat;

pub fn routes(route: &mut Router) {
    route.middleware(wajib_token_perangkat).group(|route| {
        route.get("/perangkat", api_perangkat::show);
    });
}
