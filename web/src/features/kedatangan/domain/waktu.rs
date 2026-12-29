//! Waktu kedatangan dan penitipan disimpan presisi menit (D-10, 03-data-model).

use std::time::{Duration, SystemTime};

/// Detik di dalam menit dibuang.
pub fn bulatkan_menit(waktu: SystemTime) -> SystemTime {
    let detik = waktu
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |sejak| sejak.as_secs());
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik - detik % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ked_01_detik_dibuang_ke_awal_menit() {
        let waktu = SystemTime::UNIX_EPOCH + Duration::from_millis(1_800_000_059_999);

        let menit = bulatkan_menit(waktu);

        assert_eq!(
            menit,
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000)
        );
    }
}
