//! Kunci santri yang datanya dihapus, di memori untuk tes use case (D-103). Menyimpan isi
//! sidiknya apa adanya; adaptor database menyimpan HMAC-nya.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{KunciSantriLama, RepositoriKunciDihapus, isi_sidik};

#[derive(Default)]
pub struct KunciDihapusMemori {
    isi: Mutex<Vec<String>>,
}

impl KunciDihapusMemori {
    pub fn dengan(kunci: &KunciSantriLama) -> Self {
        let memori = Self::default();
        memori.isi.lock().unwrap().push(isi_sidik(kunci));
        memori
    }

    pub fn semua(&self) -> Vec<String> {
        self.isi.lock().unwrap().clone()
    }
}

impl RepositoriKunciDihapus for &KunciDihapusMemori {
    async fn simpan(&self, kunci: &KunciSantriLama) -> Result<(), GalatPenyimpanan> {
        self.isi.lock().unwrap().push(isi_sidik(kunci));
        Ok(())
    }

    async fn is_dihapus(&self, kunci: &KunciSantriLama) -> Result<bool, GalatPenyimpanan> {
        Ok(self.isi.lock().unwrap().contains(&isi_sidik(kunci)))
    }
}
