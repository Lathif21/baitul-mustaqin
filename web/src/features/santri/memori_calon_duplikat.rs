//! Fake port calon duplikat di memori untuk tes unit use case (SAN-07).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;

use super::domain::{CalonDuplikat, Penggabungan, RepositoriCalonDuplikat};

/// Keputusan yang tercatat: (ID calon, pengguna yang memutuskan).
#[derive(Default)]
pub struct CalonDuplikatMemori {
    terbuka: Mutex<Vec<CalonDuplikat>>,
    ditolak: Mutex<Vec<(String, String)>>,
    digabung: Mutex<Vec<(Penggabungan, String)>>,
}

impl CalonDuplikatMemori {
    pub fn dengan(calon: CalonDuplikat) -> Self {
        Self {
            terbuka: Mutex::new(vec![calon]),
            ..Self::default()
        }
    }

    pub fn ditolak(&self) -> Vec<(String, String)> {
        self.ditolak.lock().unwrap().clone()
    }

    pub fn digabung(&self) -> Vec<(Penggabungan, String)> {
        self.digabung.lock().unwrap().clone()
    }

    fn tutup(&self, calon_id: &str) -> bool {
        let mut terbuka = self.terbuka.lock().unwrap();
        let sebelum = terbuka.len();
        terbuka.retain(|calon| calon.id != calon_id);
        terbuka.len() < sebelum
    }
}

/// Cakupan tidak disaring di sini: penyaringan wilayah diuji di tes database.
impl RepositoriCalonDuplikat for &CalonDuplikatMemori {
    async fn daftar_terbuka(
        &self,
        _cakupan: &CakupanWilayah,
    ) -> Result<Vec<CalonDuplikat>, GalatPenyimpanan> {
        Ok(self.terbuka.lock().unwrap().clone())
    }

    async fn terbuka(
        &self,
        id: &str,
        _cakupan: &CakupanWilayah,
    ) -> Result<Option<CalonDuplikat>, GalatPenyimpanan> {
        let terbuka = self.terbuka.lock().unwrap();
        Ok(terbuka.iter().find(|calon| calon.id == id).cloned())
    }

    async fn tandai_bukan_duplikat(
        &self,
        calon_id: &str,
        oleh: &str,
    ) -> Result<bool, GalatPenyimpanan> {
        if !self.tutup(calon_id) {
            return Ok(false);
        }
        let keputusan = (calon_id.to_owned(), oleh.to_owned());
        self.ditolak.lock().unwrap().push(keputusan);
        Ok(true)
    }

    async fn gabungkan(
        &self,
        gabungan: &Penggabungan,
        oleh: &str,
    ) -> Result<bool, GalatPenyimpanan> {
        if !self.tutup(&gabungan.calon_id) {
            return Ok(false);
        }
        let keputusan = (gabungan.clone(), oleh.to_owned());
        self.digabung.lock().unwrap().push(keputusan);
        Ok(true)
    }
}
