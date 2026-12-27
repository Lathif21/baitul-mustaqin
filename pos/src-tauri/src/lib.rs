//! Inti Rust aplikasi pos (Tauri 2). Tampilan Vue hanya memanggil perintah di `*/commands.rs`;
//! aturan bisnis ada di Rust dan di crate `aturan` yang sama dengan server (D-49, OFF-05).

pub mod aplikasi;
pub mod penyimpanan;
pub mod santri;
pub mod scan;
#[cfg(test)]
mod tes;

use std::error::Error;
use std::sync::Mutex;

use tauri::{App, Manager};

use aplikasi::KeadaanAplikasi;

const NAMA_DATABASE: &str = "pos.sqlite3";

/// Menjalankan jendela aplikasi; dipanggil dari `main.rs`.
pub fn jalankan() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(siapkan_keadaan)
        .invoke_handler(tauri::generate_handler![
            aplikasi::commands::status_aplikasi,
            santri::commands::cari_santri,
            scan::commands::pindai,
        ])
        .run(tauri::generate_context!())
}

/// Membuka database lokal di folder data aplikasi sebelum jendela pertama dipakai.
fn siapkan_keadaan(app: &mut App) -> Result<(), Box<dyn Error>> {
    let folder = app.path().app_data_dir()?;
    std::fs::create_dir_all(&folder)?;
    let koneksi = penyimpanan::infrastructure::buka(&folder.join(NAMA_DATABASE))?;
    app.manage(KeadaanAplikasi {
        database: Mutex::new(koneksi),
    });
    Ok(())
}
