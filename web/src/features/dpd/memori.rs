//! Repositori DPD di memori untuk tes unit use case.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{Dpd, GagalSimpanDpd, RepositoriDpd};

#[derive(Default)]
pub struct RepositoriDpdMemori {
    dpd: Mutex<Vec<Dpd>>,
}

impl RepositoriDpdMemori {
    pub fn jumlah(&self) -> usize {
        self.dpd.lock().unwrap().len()
    }
}

impl RepositoriDpd for &RepositoriDpdMemori {
    async fn temukan(&self, id: &str) -> Result<Option<Dpd>, GalatPenyimpanan> {
        let semua = self.dpd.lock().unwrap();
        Ok(semua.iter().find(|dpd| dpd.id == id).cloned())
    }

    async fn temukan_untuk(
        &self,
        kode_kabkota: &KodeWilayah,
    ) -> Result<Option<Dpd>, GalatPenyimpanan> {
        let semua = self.dpd.lock().unwrap();
        Ok(semua
            .iter()
            .find(|dpd| &dpd.kode_kabkota == kode_kabkota)
            .cloned())
    }

    async fn buat(&self, kode_kabkota: &KodeWilayah, nama: &str) -> Result<Dpd, GagalSimpanDpd> {
        let mut semua = self.dpd.lock().unwrap();
        if semua.iter().any(|dpd| &dpd.kode_kabkota == kode_kabkota) {
            return Err(GagalSimpanDpd::SudahAda);
        }
        let dpd = Dpd {
            id: format!("dpd-{}", semua.len() + 1),
            kode_kabkota: kode_kabkota.clone(),
            nama: nama.to_owned(),
        };
        semua.push(dpd.clone());
        Ok(dpd)
    }
}
