//! Fake port NIK di memori untuk tes unit use case.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{Nik, PemilikNik, RepositoriPemilikNik};

#[derive(Default)]
pub struct PemilikNikMemori {
    terdaftar: Mutex<Vec<(String, PemilikNik)>>,
}

impl PemilikNikMemori {
    pub fn daftarkan(&self, nik: &str, pemilik: PemilikNik) {
        self.terdaftar
            .lock()
            .unwrap()
            .push((nik.to_owned(), pemilik));
    }
}

impl RepositoriPemilikNik for &PemilikNikMemori {
    async fn cari(&self, nik: &Nik) -> Result<Option<PemilikNik>, GalatPenyimpanan> {
        let terdaftar = self.terdaftar.lock().unwrap();
        let pemilik = terdaftar.iter().find(|(nilai, _)| nilai == nik.nilai());
        Ok(pemilik.map(|(_, pemilik)| pemilik.clone()))
    }
}
