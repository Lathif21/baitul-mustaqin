//! Tugas terjadwal log aktivitas.

use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::log::use_cases::HapusLogKedaluwarsa;

/// LOG-03: menghapus entri log yang berumur lebih dari 6 bulan. Aman dijalankan dua kali.
pub async fn hapus_log_kedaluwarsa() -> laravel::Result<()> {
    let terhapus = HapusLogKedaluwarsa::new(RepositoriLogDatabase)
        .jalankan(crate::waktu::sekarang())
        .await?;
    tracing::info!(terhapus, "log aktivitas kedaluwarsa dihapus");
    Ok(())
}
