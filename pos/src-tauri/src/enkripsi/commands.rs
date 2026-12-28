//! Perintah status BitLocker untuk spanduk di tampilan (D-99).

use tauri::AppHandle;

use super::domain::StatusBitLocker;
use super::infrastructure::BitLockerWindows;
use super::use_cases::periksa_bitlocker;
use crate::aplikasi::{PesanGalat, folder_data};

/// PowerShell butuh sekitar satu detik, jadi dijalankan di luar utas jendela.
#[tauri::command]
pub async fn status_bitlocker(app: AppHandle) -> Result<StatusBitLocker, PesanGalat> {
    let Ok(folder) = folder_data(&app) else {
        return Ok(StatusBitLocker::TidakDiketahui);
    };
    let tugas = move || periksa_bitlocker(&folder, &BitLockerWindows);
    Ok(tauri::async_runtime::spawn_blocking(tugas)
        .await
        .unwrap_or(StatusBitLocker::TidakDiketahui))
}
