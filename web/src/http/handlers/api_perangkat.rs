//! API pos (AUTH-05, D-76): perangkat pemilik token, untuk memeriksa token saat pos dipasang.

use laravel::http::Request;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::features::akun::domain::PerangkatPos;

/// Middleware `wajib_token_perangkat` sudah menaruh perangkat di request; tanpanya 401.
pub async fn show(request: Request) -> laravel::Result<Json<Value>> {
    let Some(perangkat) = request.extension::<PerangkatPos>() else {
        return Err(laravel::abort(401));
    };
    Ok(Json(json!({ "id": perangkat.id, "nama": perangkat.nama })))
}
