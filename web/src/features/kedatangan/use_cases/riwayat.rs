//! Kedatangan santri untuk profil (SAN-05, D-82), dibatasi cakupan wilayah pengguna (AUTH-03).

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::{RepositoriRiwayatKedatangan, RiwayatKedatangan};

pub struct LihatRiwayatKedatangan<R> {
    repositori: R,
}

impl<R: RepositoriRiwayatKedatangan> LihatRiwayatKedatangan<R> {
    pub fn new(repositori: R) -> Self {
        Self { repositori }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<RiwayatKedatangan, GalatPenyimpanan> {
        let kedatangan = self
            .repositori
            .kedatangan_santri(santri_id, cakupan)
            .await?;
        Ok(RiwayatKedatangan::baru(kedatangan))
    }
}

#[cfg(test)]
#[path = "riwayat_tests.rs"]
mod tests;
