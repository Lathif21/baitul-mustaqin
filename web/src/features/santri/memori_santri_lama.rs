//! Fake penyimpanan santri data lama di memori untuk tes use case impor (IMP-04 s.d. IMP-06).

use std::sync::Mutex;

use super::domain::{GagalSimpanSantri, RepositoriSantriLama, SantriLamaBaru};

#[derive(Default)]
pub struct SantriLamaMemori {
    pub tersimpan: Mutex<Vec<SantriLamaBaru>>,
    /// NIK yang sudah dipakai santri lain: menyimpannya ditolak seperti indeks unik (NIK-02).
    pub nik_terpakai: Vec<String>,
}

impl SantriLamaMemori {
    pub fn dengan_nik_terpakai(nik: &str) -> Self {
        Self {
            nik_terpakai: vec![nik.to_owned()],
            ..Self::default()
        }
    }

    pub fn semua(&self) -> Vec<SantriLamaBaru> {
        self.tersimpan.lock().unwrap().clone()
    }
}

impl RepositoriSantriLama for &SantriLamaMemori {
    async fn simpan_lama(&self, santri: &SantriLamaBaru) -> Result<String, GagalSimpanSantri> {
        let nik = santri.nik.as_ref().map(|nik| nik.nilai().to_owned());
        if nik.is_some_and(|nik| self.nik_terpakai.contains(&nik)) {
            return Err(GagalSimpanSantri::NikSudahDipakai);
        }
        let mut tersimpan = self.tersimpan.lock().unwrap();
        tersimpan.push(santri.clone());
        Ok(format!("santri-{}", tersimpan.len()))
    }
}
