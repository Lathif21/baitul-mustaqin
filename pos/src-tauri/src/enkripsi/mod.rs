//! Peringatan BitLocker di komputer pos (PRIV-06, D-99): data santri di komputer pos dilindungi
//! enkripsi drive. Bila BitLocker drive folder data tidak aktif, tampilan memasang spanduk
//! kuning, tetapi pos tetap bisa dipakai. Perintahnya plugin di dalam aplikasi (`build.rs`),
//! dipanggil tampilan sebagai `plugin:enkripsi|status_bitlocker`.

pub mod commands;
pub mod domain;
pub mod infrastructure;
pub mod use_cases;

use tauri::Wry;
use tauri::plugin::TauriPlugin;

pub fn plugin() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("enkripsi")
        .invoke_handler(tauri::generate_handler![commands::status_bitlocker])
        .build()
}
