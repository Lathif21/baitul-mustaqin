//! Token perangkat pos untuk semua rute `/api/pos/` (AUTH-05, D-76): token `Bearer` yang
//! tidak dikenal atau sudah dicabut dibalas 401 dengan kode `token_tidak_sah`. Perangkat yang
//! dikenali ditaruh di request untuk handler.

use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::features::akun::domain::PerangkatPos;
use crate::features::akun::infrastructure::RepositoriPerangkatDatabase;
use crate::features::akun::use_cases::KenaliPerangkat;
use crate::waktu::sekarang;

#[middleware]
pub async fn wajib_token_perangkat(mut request: Request, next: Next) -> laravel::Result<Response> {
    let Some(perangkat) = kenali(&request).await? else {
        return Ok(tolak());
    };
    request.extensions_mut().insert(perangkat);
    Ok(next.run(request).await)
}

async fn kenali(request: &Request) -> laravel::Result<Option<PerangkatPos>> {
    let Some(token) = request.bearer_token() else {
        return Ok(None);
    };
    let kenali = KenaliPerangkat::new(RepositoriPerangkatDatabase);
    Ok(kenali.jalankan(token, sekarang()).await?)
}

fn tolak() -> Response {
    let isi = json!({
        "kode": "token_tidak_sah",
        "pesan": "Token perangkat tidak dikenal atau sudah dicabut.",
    });
    (StatusCode::UNAUTHORIZED, Json(isi)).into_response()
}
