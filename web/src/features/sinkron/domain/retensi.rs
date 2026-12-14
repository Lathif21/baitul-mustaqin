//! Retensi aksi perangkat (D-84): isi aksi dan catatan tinjauan bisa memuat data pribadi, jadi
//! barisnya dihapus setelah 6 bulan seperti log aktivitas.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;

/// Umur aksi perangkat dalam bulan kalender sebelum dihapus.
pub const UMUR_AKSI_BULAN: u32 = 6;

pub trait RepositoriRetensiAksi {
    /// Menghapus aksi diterima yang diterima server, dan aksi ditinjau yang ditinjau, lebih dari
    /// [`UMUR_AKSI_BULAN`] bulan sebelum `sekarang`. Aksi yang masih perlu ditinjau tetap ada.
    fn hapus_yang_kedaluwarsa(
        &self,
        sekarang: SystemTime,
    ) -> impl Future<Output = Result<u64, GalatPenyimpanan>> + Send;
}
