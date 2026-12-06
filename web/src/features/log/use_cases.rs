use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;

use super::domain::{FilterLog, HalamanLog, RepositoriLog};

/// Admin melihat log dengan filter pengguna, aksi, dan tanggal (LOG-04).
pub struct LihatLog<R> {
    log: R,
}

impl<R: RepositoriLog> LihatLog<R> {
    pub fn new(log: R) -> Self {
        Self { log }
    }

    pub async fn jalankan(
        &self,
        filter: &FilterLog,
        halaman: u32,
    ) -> Result<HalamanLog, GalatPenyimpanan> {
        self.log.daftar(filter, halaman.max(1)).await
    }
}

/// Dijalankan scheduler setiap hari (LOG-03).
pub struct HapusLogKedaluwarsa<R> {
    log: R,
}

impl<R: RepositoriLog> HapusLogKedaluwarsa<R> {
    pub fn new(log: R) -> Self {
        Self { log }
    }

    pub async fn jalankan(&self, sekarang: SystemTime) -> Result<u64, GalatPenyimpanan> {
        self.log.hapus_yang_kedaluwarsa(sekarang).await
    }
}
