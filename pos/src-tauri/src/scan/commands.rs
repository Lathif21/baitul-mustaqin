use tauri::State;

use super::use_cases::{HasilScan, Pindai};
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};
use crate::santri::infrastructure::RepositoriSantriSqlite;

/// UI-01: satu scan dari scanner (isi diakhiri Enter) atau ketikan.
#[tauri::command]
pub async fn pindai(
    keadaan: State<'_, KeadaanAplikasi>,
    isi: String,
) -> Result<HasilScan, PesanGalat> {
    let santri = RepositoriSantriSqlite {
        database: &keadaan.database,
    };
    Ok(Pindai::new(santri).jalankan(&isi).await?)
}
