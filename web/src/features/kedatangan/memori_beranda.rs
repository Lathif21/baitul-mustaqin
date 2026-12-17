//! Fake kedatangan aktif untuk tes use case beranda.

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;

use super::domain::{KedatanganDiPondok, RepositoriBerandaKedatangan};

/// Kedatangan aktif dengan kode kab/kota domisili terkini santrinya.
#[derive(Default)]
pub struct BerandaKedatanganMemori {
    pub di_pondok: Vec<(String, KedatanganDiPondok)>,
}

impl BerandaKedatanganMemori {
    fn dalam(&self, cakupan: &CakupanWilayah) -> Vec<KedatanganDiPondok> {
        let kabkota = cakupan.kode_kabkota().map(|kode| kode.nilai());
        let dalam_cakupan = |kode: &String| kabkota.is_none_or(|k| k == kode);
        self.di_pondok
            .iter()
            .filter(|(kode, _)| dalam_cakupan(kode))
            .map(|(_, kedatangan)| kedatangan.clone())
            .collect()
    }
}

impl RepositoriBerandaKedatangan for &BerandaKedatanganMemori {
    async fn di_pondok(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<KedatanganDiPondok>, GalatPenyimpanan> {
        Ok(self.dalam(cakupan))
    }

    async fn jumlah_aktif(&self, cakupan: &CakupanWilayah) -> Result<u64, GalatPenyimpanan> {
        Ok(self.dalam(cakupan).len() as u64)
    }
}
