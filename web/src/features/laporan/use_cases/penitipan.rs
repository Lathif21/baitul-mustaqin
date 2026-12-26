//! Ekspor Laporan Penitipan (LAP-03, D-88), hanya Admin; periode boleh kosong.

use crate::features::laporan::domain::{Buku, Periode, RepositoriLaporanPenitipan, buku_penitipan};
use crate::features::log::domain::{KonteksAksi, PencatatAktivitas};

use super::GagalEkspor;
use super::catat::catat_ekspor;

pub struct EksporLaporanPenitipan<R, L> {
    repositori: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriLaporanPenitipan, L: PencatatAktivitas> EksporLaporanPenitipan<R, L> {
    pub fn new(repositori: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            repositori,
            log,
            konteks,
        }
    }

    pub async fn jalankan(&self, periode: Option<Periode>) -> Result<Buku, GagalEkspor> {
        let loker = self.repositori.loker().await?;
        let penitipan = match periode {
            Some(periode) => self.repositori.penitipan(&periode.rentang()).await?,
            None => Vec::new(),
        };
        let label = periode.map_or_else(|| "tanpa_rentang".to_owned(), Periode::label);
        catat_ekspor(
            &self.log,
            &self.konteks,
            &format!("laporan_penitipan {label}"),
        )
        .await?;
        Ok(buku_penitipan(periode, &loker, &penitipan))
    }
}
