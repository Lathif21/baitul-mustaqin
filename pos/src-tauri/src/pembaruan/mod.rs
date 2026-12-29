//! Pembaruan otomatis aplikasi pos (OP-14, OP-15, D-98): tampilan memeriksa saat dibuka dan tiap
//! 6 jam; Admin memasang dengan satu klik. Perintahnya plugin di dalam aplikasi (`build.rs`),
//! dipanggil tampilan sebagai `plugin:pembaruan|periksa` dan `plugin:pembaruan|pasang`.

pub mod commands;
pub mod domain;
pub mod infrastructure;
pub mod use_cases;

use tauri::Wry;
use tauri::plugin::TauriPlugin;

pub fn plugin() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("pembaruan")
        .invoke_handler(tauri::generate_handler![
            commands::periksa,
            commands::pasang
        ])
        .build()
}
