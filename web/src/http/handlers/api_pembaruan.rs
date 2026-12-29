//! API pos (OP-15, D-98): pembaruan aplikasi pos untuk updater Tauri. Jawaban 204 berarti tidak
//! ada pembaruan; versi yang bukan `MAYOR.MINOR.PATCH` menjadi 404 sebelum menyentuh disk.

use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use serde_json::json;

use crate::features::pembaruan::domain::{VersiPos, is_platform_didukung};
use crate::features::pembaruan::infrastructure::{GudangRilisDisk, jalur_installer};
use crate::features::pembaruan::use_cases::CariPembaruan;

pub async fn periksa(
    Params((target, arch, versi)): Params<(String, String, String)>,
) -> laravel::Result<Response> {
    let terpasang = versi_sah(&versi)?;
    if !is_platform_didukung(&target, &arch) {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let Some(rilis) = CariPembaruan::new(GudangRilisDisk)
        .jalankan(terpasang)
        .await?
    else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    let isi = json!({
        "version": rilis.versi.to_string(),
        "notes": rilis.catatan,
        "url": route!(unduh, rilis.versi.to_string())?,
        "signature": rilis.tanda_tangan,
    });
    Ok(Json(isi).into_response())
}

pub async fn unduh(Params(versi): Params<String>) -> laravel::Result<FileResponse> {
    let versi = versi_sah(&versi)?;
    let nama = format!("pos-baitul-mustaqin-{versi}-setup.exe");
    Ok(storage::download(&jalur_installer(versi))?.name(nama))
}

fn versi_sah(teks: &str) -> laravel::Result<VersiPos> {
    VersiPos::dari_teks(teks).ok_or_else(|| laravel::abort(404))
}
