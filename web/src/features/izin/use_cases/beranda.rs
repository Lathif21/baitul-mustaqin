//! Jumlah izin aktif di beranda (D-68), dalam cakupan pengguna (D-55).

use crate::bersama::GalatPenyimpanan;
use crate::features::izin::domain::{Pembaca, RepositoriBerandaIzin};

pub struct HitungIzinAktif<R> {
    repositori: R,
}

impl<R: RepositoriBerandaIzin> HitungIzinAktif<R> {
    pub fn new(repositori: R) -> Self {
        Self { repositori }
    }

    pub async fn jalankan(&self, pembaca: &Pembaca<'_>) -> Result<u64, GalatPenyimpanan> {
        self.repositori.jumlah_aktif(pembaca).await
    }
}
