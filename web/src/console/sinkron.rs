//! Tugas terjadwal sinkronisasi pos.

use crate::features::sinkron::infrastructure::RepositoriRetensiAksiDatabase;
use crate::features::sinkron::use_cases::HapusAksiKedaluwarsa;

/// D-84: menghapus aksi perangkat yang berumur lebih dari 6 bulan. Aman dijalankan dua kali.
pub async fn hapus_aksi_kedaluwarsa() -> laravel::Result<()> {
    let terhapus = HapusAksiKedaluwarsa::new(RepositoriRetensiAksiDatabase)
        .jalankan(crate::waktu::sekarang())
        .await?;
    tracing::info!(terhapus, "aksi perangkat kedaluwarsa dihapus");
    Ok(())
}
