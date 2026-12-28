//! Fake port ubah data santri di memori untuk tes unit use case (D-100).

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{RepositoriUbahSantri, SantriUntukUbah, UbahanSantri};

/// Yang tersimpan per santri: nama dan foto baru.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UbahanTersimpan {
    pub nama: String,
    pub foto_path: Option<String>,
}

#[derive(Default)]
pub struct UbahSantriMemori {
    santri: Mutex<HashMap<String, SantriUntukUbah>>,
    tersimpan: Mutex<HashMap<String, UbahanTersimpan>>,
    pub is_gagal: bool,
}

impl UbahSantriMemori {
    pub fn dengan_santri(id: &str, santri: SantriUntukUbah) -> Self {
        let memori = Self::default();
        memori.santri.lock().unwrap().insert(id.to_owned(), santri);
        memori
    }

    pub fn tersimpan(&self, id: &str) -> Option<UbahanTersimpan> {
        self.tersimpan.lock().unwrap().get(id).cloned()
    }
}

impl RepositoriUbahSantri for &UbahSantriMemori {
    async fn untuk_ubah(&self, id: &str) -> Result<Option<SantriUntukUbah>, GalatPenyimpanan> {
        Ok(self.santri.lock().unwrap().get(id).cloned())
    }

    async fn simpan_ubahan(&self, ubahan: &UbahanSantri) -> Result<(), GalatPenyimpanan> {
        if self.is_gagal {
            return Err(GalatPenyimpanan::dari("simpan gagal"));
        }
        let tersimpan = UbahanTersimpan {
            nama: ubahan.data.nama.clone(),
            foto_path: ubahan.foto_path.clone(),
        };
        let mut semua = self.tersimpan.lock().unwrap();
        semua.insert(ubahan.santri_id.clone(), tersimpan);
        Ok(())
    }
}
