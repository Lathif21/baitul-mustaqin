//! Cetak (ulang) tanda terima penitipan aktif santri (TTP-02).

use super::domain::{GalatPrinter, PrinterStruk, SumberTandaTerima};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

#[derive(Debug, thiserror::Error)]
pub enum GagalCetak {
    #[error("santri tidak punya penitipan aktif")]
    TidakAdaPenitipanAktif,
    #[error(transparent)]
    Printer(#[from] GalatPrinter),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

pub struct CetakTandaTerima<S, P> {
    sumber: S,
    printer: P,
}

impl<S: SumberTandaTerima, P: PrinterStruk> CetakTandaTerima<S, P> {
    pub fn new(sumber: S, printer: P) -> Self {
        Self { sumber, printer }
    }

    pub async fn jalankan(&self, santri_id: &str) -> Result<(), GagalCetak> {
        let data = self.sumber.tanda_terima(santri_id).await?;
        let data = data.ok_or(GagalCetak::TidakAdaPenitipanAktif)?;
        self.printer.cetak(&data).await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
