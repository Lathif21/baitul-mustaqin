//! Fake keputusan pencocokan kab/kota di memori untuk tes unit use case (IMP-03).

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{KabkotaTerpilih, KeputusanAdmin, Pencocokan, RepositoriPencocokan};

#[derive(Default)]
pub struct PencocokanMemori {
    /// Kunci kab/kota baris terbaca per batch, seperti yang tersimpan di `impor_baris`.
    pub kunci_batch: Mutex<HashMap<String, Vec<String>>>,
    pub tersimpan: Mutex<Vec<Pencocokan>>,
}

impl PencocokanMemori {
    pub fn dengan_batch(batch_id: &str, kunci: &[&str]) -> Self {
        let semua = kunci.iter().map(|satu| (*satu).to_owned()).collect();
        let memori = Self::default();
        memori
            .kunci_batch
            .lock()
            .unwrap()
            .insert(batch_id.to_owned(), semua);
        memori
    }

    pub fn untuk(&self, teks: &str) -> Option<Pencocokan> {
        let semua = self.tersimpan.lock().unwrap();
        semua.iter().find(|satu| satu.teks == teks).cloned()
    }
}

impl RepositoriPencocokan for &PencocokanMemori {
    async fn kunci_tanpa_keputusan(&self, batch_id: &str) -> Result<Vec<String>, GalatPenyimpanan> {
        let kunci = self.kunci_batch.lock().unwrap();
        let mut belum: Vec<String> = kunci.get(batch_id).cloned().unwrap_or_default();
        belum.retain(|satu| self.untuk(satu).is_none());
        belum.sort();
        belum.dedup();
        Ok(belum)
    }

    async fn simpan_otomatis(
        &self,
        kunci: &str,
        kode: Option<&KodeWilayah>,
    ) -> Result<(), GalatPenyimpanan> {
        if self.untuk(kunci).is_some() {
            return Ok(());
        }
        let kabkota = kode.map(|kode| KabkotaTerpilih {
            kode: kode.clone(),
            nama: format!("Kab/kota {}", kode.nilai()),
        });
        let mut semua = self.tersimpan.lock().unwrap();
        let id = format!("pencocokan-{}", semua.len() + 1);
        semua.push(Pencocokan {
            id,
            teks: kunci.to_owned(),
            kabkota,
            is_otomatis: true,
            jumlah_baris: 1,
        });
        Ok(())
    }

    async fn daftar(&self) -> Result<Vec<Pencocokan>, GalatPenyimpanan> {
        let mut semua = self.tersimpan.lock().unwrap().clone();
        semua.sort_by(|a, b| (a.kabkota.is_some(), &a.teks).cmp(&(b.kabkota.is_some(), &b.teks)));
        Ok(semua)
    }

    async fn temukan(&self, id: &str) -> Result<Option<Pencocokan>, GalatPenyimpanan> {
        let semua = self.tersimpan.lock().unwrap();
        Ok(semua.iter().find(|satu| satu.id == id).cloned())
    }

    async fn putuskan(&self, keputusan: &KeputusanAdmin) -> Result<(), GalatPenyimpanan> {
        let mut semua = self.tersimpan.lock().unwrap();
        if let Some(satu) = semua.iter_mut().find(|satu| satu.id == keputusan.id) {
            satu.kabkota = Some(KabkotaTerpilih {
                kode: keputusan.kode.clone(),
                nama: format!("Kab/kota {}", keputusan.kode.nilai()),
            });
            satu.is_otomatis = false;
        }
        Ok(())
    }
}
