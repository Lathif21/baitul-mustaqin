// Build rilis di Windows tidak membuka jendela konsol di samping aplikasi.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> tauri::Result<()> {
    pos::jalankan()
}
