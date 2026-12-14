//! Penghapusan aksi perangkat yang melewati masa simpan (D-84).

use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::sinkron::domain::RepositoriRetensiAksi;

pub struct HapusAksiKedaluwarsa<R> {
    aksi: R,
}

impl<R: RepositoriRetensiAksi> HapusAksiKedaluwarsa<R> {
    pub fn new(aksi: R) -> Self {
        Self { aksi }
    }

    pub async fn jalankan(&self, sekarang: SystemTime) -> Result<u64, GalatPenyimpanan> {
        self.aksi.hapus_yang_kedaluwarsa(sekarang).await
    }
}
