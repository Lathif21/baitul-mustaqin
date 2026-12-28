//! Periksa dan pasang pembaruan aplikasi pos (OP-15, D-98). Pemasangan hanya atas klik Admin.

use serde::Serialize;

use super::domain::{GagalPembaruan, InfoPembaruan, Penyinkron, SumberPembaruan};

/// Hasil pemeriksaan untuk spanduk di tampilan.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum StatusPembaruan {
    Tersedia(InfoPembaruan),
    Terbaru,
    /// Offline, belum dipasang, atau server bukan https: dicoba lagi pada pemeriksaan berikutnya.
    TidakDiperiksa,
}

pub struct PeriksaPembaruan<S> {
    sumber: S,
}

impl<S: SumberPembaruan> PeriksaPembaruan<S> {
    pub fn new(sumber: S) -> Self {
        Self { sumber }
    }

    pub async fn jalankan(&self) -> Result<StatusPembaruan, GagalPembaruan> {
        match self.sumber.periksa().await {
            Ok(Some(info)) => Ok(StatusPembaruan::Tersedia(info)),
            Ok(None) => Ok(StatusPembaruan::Terbaru),
            Err(
                GagalPembaruan::TidakTerjangkau
                | GagalPembaruan::BelumDipasang
                | GagalPembaruan::BukanHttps,
            ) => Ok(StatusPembaruan::TidakDiperiksa),
            Err(
                galat @ (GagalPembaruan::TandaTanganTidakSah
                | GagalPembaruan::TidakAdaPembaruan
                | GagalPembaruan::Gagal(_)),
            ) => Err(galat),
        }
    }
}

pub struct PasangPembaruan<S, P> {
    sumber: S,
    penyinkron: P,
}

impl<S: SumberPembaruan, P: Penyinkron> PasangPembaruan<S, P> {
    pub fn new(sumber: S, penyinkron: P) -> Self {
        Self { sumber, penyinkron }
    }

    pub async fn jalankan(&self) -> Result<(), GagalPembaruan> {
        self.penyinkron.sinkronkan().await;
        self.sumber.pasang().await
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
