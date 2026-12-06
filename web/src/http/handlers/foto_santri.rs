use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::str::Uuid;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::infrastructure::RepositoriSantriDatabase;
use crate::features::santri::use_cases::LihatFotoSantri;
use crate::http::cakupan::cakupan_untuk;

/// PRIV-04: foto santri dari disk privat, hanya untuk Admin atau DPD yang wilayahnya mencakup
/// santri itu. Selain itu 404, sama seperti santri yang tidak ada (D-55).
pub async fn show(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<FileResponse> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let path = LihatFotoSantri::new(RepositoriSantriDatabase)
        .jalankan(&id.to_string(), &cakupan)
        .await?;
    let Some(path) = path else {
        return Err(laravel::abort(404));
    };
    storage::response(&path)
}
