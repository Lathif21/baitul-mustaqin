//! Waktu server untuk crate `aturan` (D-75), yang memakai `jiff::Timestamp`.

use std::time::SystemTime;

use jiff::Timestamp;

/// Waktu di luar jangkauan jiff (sebelum tahun -9999 atau setelah 9999) tidak terjadi di aplikasi
/// ini; bila terjadi, dianggap awal epoch seperti `Tanggal::wib_pada`.
pub fn waktu_aturan(waktu: SystemTime) -> Timestamp {
    Timestamp::try_from(waktu).unwrap_or(Timestamp::UNIX_EPOCH)
}
