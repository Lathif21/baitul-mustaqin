//! Cari santri di salinan lokal (SAN-03).

use super::domain::{BATAS_HASIL_CARI, HasilCari, KataKunciSantri, RepositoriSantri};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

pub struct CariSantri<R> {
    repositori: R,
}

impl<R: RepositoriSantri> CariSantri<R> {
    pub fn new(repositori: R) -> Self {
        Self { repositori }
    }

    /// Mengambil satu baris lebih dari batas untuk tahu masih ada santri lain yang cocok.
    pub async fn jalankan(&self, kata: &KataKunciSantri) -> Result<HasilCari, GalatPenyimpanan> {
        let mut santri = self.repositori.cari(kata, BATAS_HASIL_CARI + 1).await?;
        let ada_lainnya = santri.len() > BATAS_HASIL_CARI;
        santri.truncate(BATAS_HASIL_CARI);
        Ok(HasilCari {
            santri,
            ada_lainnya,
        })
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
