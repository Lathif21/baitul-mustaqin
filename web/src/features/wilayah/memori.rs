//! Repositori wilayah di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{KodeWilayah, RepositoriWilayah, Wilayah};

#[derive(Default)]
pub struct RepositoriWilayahMemori {
    wilayah: Mutex<HashMap<KodeWilayah, Wilayah>>,
}

impl RepositoriWilayahMemori {
    pub fn jumlah(&self) -> usize {
        self.wilayah.lock().unwrap().len()
    }
}

impl RepositoriWilayah for &RepositoriWilayahMemori {
    async fn simpan_semua(&self, wilayah: &[Wilayah]) -> Result<(), GalatPenyimpanan> {
        let mut tersimpan = self.wilayah.lock().unwrap();
        for satu in wilayah {
            tersimpan.insert(satu.kode.clone(), satu.clone());
        }
        Ok(())
    }

    async fn temukan(&self, kode: &KodeWilayah) -> Result<Option<Wilayah>, GalatPenyimpanan> {
        Ok(self.wilayah.lock().unwrap().get(kode).cloned())
    }
}
