//! Fake port penyimpanan batch impor di memori untuk tes use case (IMP-04 s.d. IMP-06).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{BarisDisimpan, BarisSiap, RepositoriSimpanImpor};

#[derive(Default)]
pub struct SimpanImporMemori {
    pub siap: Vec<BarisSiap>,
    pub dicatat: Mutex<Vec<BarisDisimpan>>,
    pub mulai: Mutex<bool>,
}

impl SimpanImporMemori {
    pub fn dengan_baris(siap: Vec<BarisSiap>) -> Self {
        Self {
            siap,
            ..Self::default()
        }
    }

    pub fn catatan(&self) -> Vec<BarisDisimpan> {
        self.dicatat.lock().unwrap().clone()
    }
}

impl RepositoriSimpanImpor for &SimpanImporMemori {
    async fn mulai_simpan(&self, _batch_id: &str) -> Result<bool, GalatPenyimpanan> {
        let mut mulai = self.mulai.lock().unwrap();
        let is_baru = !*mulai;
        *mulai = true;
        Ok(is_baru)
    }

    async fn baris_siap(&self, _batch_id: &str) -> Result<Vec<BarisSiap>, GalatPenyimpanan> {
        Ok(self.siap.clone())
    }

    async fn catat_baris(&self, baris: &BarisDisimpan) -> Result<(), GalatPenyimpanan> {
        self.dicatat.lock().unwrap().push(baris.clone());
        Ok(())
    }

    async fn selesai_simpan(&self, _batch_id: &str) -> Result<(), GalatPenyimpanan> {
        Ok(())
    }
}
