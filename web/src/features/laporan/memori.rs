//! Fake repositori laporan untuk tes use case.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::RentangWaktu;

use super::domain::{KueriDaerah, RepositoriLaporanDaerah, SantriDaerah};

/// Mengembalikan santri tetap dan mencatat rentang yang diminta.
#[derive(Default)]
pub struct LaporanDaerahMemori {
    pub santri: Vec<SantriDaerah>,
    pub rentang_diminta: Mutex<Vec<Option<RentangWaktu>>>,
}

impl RepositoriLaporanDaerah for &LaporanDaerahMemori {
    async fn santri(&self, kueri: &KueriDaerah<'_>) -> Result<Vec<SantriDaerah>, GalatPenyimpanan> {
        if let Ok(mut diminta) = self.rentang_diminta.lock() {
            diminta.push(kueri.rentang);
        }
        Ok(self.santri.clone())
    }
}
