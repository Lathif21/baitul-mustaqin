use serde::Serialize;
use tauri::State;

use super::{KeadaanAplikasi, PesanGalat};
use crate::penyimpanan::infrastructure::versi_skema;

#[derive(Debug, Serialize)]
pub struct StatusAplikasi {
    pub versi: &'static str,
    pub versi_skema: u32,
}

#[tauri::command]
pub fn status_aplikasi(keadaan: State<'_, KeadaanAplikasi>) -> Result<StatusAplikasi, PesanGalat> {
    let koneksi = keadaan.database.lock().map_err(|_| PesanGalat {
        kode: "database_lokal_terkunci",
        pesan: "Database lokal sedang bermasalah. Tutup lalu buka lagi aplikasi.".to_owned(),
    })?;
    Ok(StatusAplikasi {
        versi: env!("CARGO_PKG_VERSION"),
        versi_skema: versi_skema(&koneksi)?,
    })
}
