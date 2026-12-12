//! Fake port pelengkapan NIK di memori untuk tes unit use case (NIK-03).

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;

use super::domain::{GagalSimpanSantri, NikDilengkapi, RepositoriLengkapiNik, SantriUntukNik};

/// NIK dan pencatat persetujuan yang tersimpan per santri.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NikTersimpan {
    pub nik: Option<String>,
    pub persetujuan_oleh: Option<String>,
}

#[derive(Default)]
pub struct LengkapiNikMemori {
    santri: Mutex<HashMap<String, SantriUntukNik>>,
    tersimpan: Mutex<HashMap<String, NikTersimpan>>,
}

impl LengkapiNikMemori {
    pub fn dengan_santri(id: &str, santri: SantriUntukNik) -> Self {
        let memori = Self::default();
        memori.santri.lock().unwrap().insert(id.to_owned(), santri);
        memori
    }

    pub fn tersimpan(&self, id: &str) -> NikTersimpan {
        self.tersimpan
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .unwrap_or_default()
    }
}

/// Cakupan tidak disaring di sini: penyaringan wilayah diuji di tes database.
impl RepositoriLengkapiNik for &LengkapiNikMemori {
    async fn untuk_nik(
        &self,
        santri_id: &str,
        _cakupan: &CakupanWilayah,
    ) -> Result<Option<SantriUntukNik>, GalatPenyimpanan> {
        Ok(self.santri.lock().unwrap().get(santri_id).copied())
    }

    async fn simpan_nik(&self, nik: &NikDilengkapi) -> Result<bool, GagalSimpanSantri> {
        let tersimpan = NikTersimpan {
            nik: Some(nik.nik.nilai().to_owned()),
            persetujuan_oleh: nik.persetujuan.as_ref().map(|p| p.oleh.clone()),
        };
        let mut semua = self.tersimpan.lock().unwrap();
        Ok(semua.insert(nik.santri_id.clone(), tersimpan).is_none())
    }
}
