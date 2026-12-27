//! Satu kali scan di halaman scan (UI-01): isi QR dibedakan, lalu kartu santri dicari di salinan
//! lokal. Santri yang belum ada di salinan lokal ditolak "data belum tersinkron" (OFF-04).

use serde::Serialize;

use super::domain::{IsiScan, bedakan_isi_scan};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::santri::domain::{KataKunciSantri, RepositoriSantri, RingkasanSantri};
use crate::santri::use_cases::CariSantri;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "jenis", rename_all = "snake_case")]
pub enum HasilScan {
    KartuSantri {
        santri: RingkasanSantri,
    },
    /// OFF-04: nomor santri sah, tetapi santrinya belum ada di salinan lokal.
    DataBelumTersinkron,
    TandaTerima {
        kode: String,
    },
    TidakDikenal,
}

pub struct Pindai<R> {
    cari: CariSantri<R>,
}

impl<R: RepositoriSantri> Pindai<R> {
    pub fn new(santri: R) -> Self {
        Self {
            cari: CariSantri::new(santri),
        }
    }

    pub async fn jalankan(&self, isi: &str) -> Result<HasilScan, GalatPenyimpanan> {
        match bedakan_isi_scan(isi) {
            IsiScan::KartuSantri { nomor_santri } => self.kartu_santri(nomor_santri).await,
            IsiScan::TandaTerima { kode } => Ok(HasilScan::TandaTerima { kode }),
            IsiScan::TidakDikenal => Ok(HasilScan::TidakDikenal),
        }
    }

    async fn kartu_santri(&self, nomor: String) -> Result<HasilScan, GalatPenyimpanan> {
        let hasil = self.cari.jalankan(&KataKunciSantri::Nomor(nomor)).await?;
        Ok(match hasil.santri.into_iter().next() {
            Some(santri) => HasilScan::KartuSantri { santri },
            None => HasilScan::DataBelumTersinkron,
        })
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
