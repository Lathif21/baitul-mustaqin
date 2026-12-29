//! Fake port hapus data pribadi santri di memori untuk tes unit use case (D-101).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;

use super::domain::{RepositoriHapusSantri, SantriUntukHapus};

#[derive(Default)]
pub struct HapusSantriMemori {
    santri: Mutex<HashMap<String, SantriUntukHapus>>,
    dihapus: Mutex<Vec<String>>,
}

impl HapusSantriMemori {
    pub fn dengan_santri(id: &str, santri: SantriUntukHapus) -> Self {
        let memori = Self::default();
        memori.santri.lock().unwrap().insert(id.to_owned(), santri);
        memori
    }

    pub fn dihapus(&self) -> Vec<String> {
        self.dihapus.lock().unwrap().clone()
    }
}

impl RepositoriHapusSantri for &HapusSantriMemori {
    async fn untuk_hapus(
        &self,
        id: &str,
        _pada: SystemTime,
    ) -> Result<Option<SantriUntukHapus>, GalatPenyimpanan> {
        Ok(self.santri.lock().unwrap().get(id).cloned())
    }

    async fn hapus_data_pribadi(&self, id: &str) -> Result<(), GalatPenyimpanan> {
        self.dihapus.lock().unwrap().push(id.to_owned());
        Ok(())
    }
}
