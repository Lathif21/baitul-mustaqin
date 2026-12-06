//! Konteks aksi web untuk log aktivitas (LOG-01): siapa yang login, dan kapan.

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::domain::KonteksAksi;

pub fn konteks_oleh(pengguna: &Pengguna) -> KonteksAksi {
    KonteksAksi::web(crate::waktu::sekarang(), Some(pengguna.id.to_string()))
}

/// Sebelum login, pelaku belum diketahui.
pub fn konteks_tamu() -> KonteksAksi {
    KonteksAksi::web(crate::waktu::sekarang(), None)
}
