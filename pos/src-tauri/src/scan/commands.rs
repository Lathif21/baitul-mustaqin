use super::domain::{IsiScan, bedakan_isi_scan as bedakan};

#[tauri::command]
pub fn bedakan_isi_scan(isi: &str) -> IsiScan {
    bedakan(isi)
}
