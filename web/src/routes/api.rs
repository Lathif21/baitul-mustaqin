//! API khusus aplikasi pos di `/api/pos/` (D-76). Setiap rute memakai token perangkat;
//! tidak ada sesi web di sini.

use laravel::prelude::*;

use crate::http::handlers::{api_aksi, api_masuk, api_pembaruan, api_perangkat, api_sinkron};
use crate::http::middleware::wajib_token_perangkat;

pub fn routes(route: &mut Router) {
    route.middleware(wajib_token_perangkat).group(|route| {
        route.get("/perangkat", api_perangkat::show);
        route.post("/masuk", api_masuk::masuk);
        route.get("/tarik/{tabel}", api_sinkron::tarik);
        route.get("/santri/{santri}", api_sinkron::santri);
        route.get("/santri/{santri}/foto", api_sinkron::foto);
        route.post("/aksi", api_aksi::kirim);
        route.get("/pembaruan/unduh/{versi}", api_pembaruan::unduh);
        route.get("/pembaruan/{target}/{arch}/{versi}", api_pembaruan::periksa);
    });
}
