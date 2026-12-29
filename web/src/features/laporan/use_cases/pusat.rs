//! Ekspor Laporan Pusat (LAP-01, D-88), hanya Admin; periode wajib.

use crate::features::laporan::domain::{Buku, Periode, RepositoriLaporanPusat, buku_pusat};
use crate::features::log::domain::{KonteksAksi, PencatatAktivitas};

use super::GagalEkspor;
use super::catat::catat_ekspor;

pub struct EksporLaporanPusat<R, L> {
    repositori: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriLaporanPusat, L: PencatatAktivitas> EksporLaporanPusat<R, L> {
    pub fn new(repositori: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            repositori,
            log,
            konteks,
        }
    }

    pub async fn jalankan(&self, periode: Periode) -> Result<Buku, GagalEkspor> {
        let kedatangan = self.repositori.kedatangan(&periode.rentang()).await?;
        let alasan = format!("laporan_pusat {}", periode.label());
        catat_ekspor(&self.log, &self.konteks, &alasan).await?;
        Ok(buku_pusat(periode, &kedatangan))
    }
}
