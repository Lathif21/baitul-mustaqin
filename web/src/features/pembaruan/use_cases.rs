//! Perangkat pos menanyakan pembaruan dengan versinya sendiri (OP-15, D-98).

use crate::bersama::GalatPenyimpanan;
use crate::features::pembaruan::domain::{GudangRilis, RilisPos, VersiPos, versi_pembaruan};

pub struct CariPembaruan<G> {
    gudang: G,
}

impl<G: GudangRilis> CariPembaruan<G> {
    pub fn new(gudang: G) -> Self {
        Self { gudang }
    }

    /// Rilis yang harus dipasang perangkat, atau `None` bila versinya sudah terbaru.
    pub async fn jalankan(
        &self,
        terpasang: VersiPos,
    ) -> Result<Option<RilisPos>, GalatPenyimpanan> {
        let tersedia = self.gudang.versi_tersedia().await?;
        match versi_pembaruan(&tersedia, terpasang) {
            Some(versi) => Ok(Some(self.gudang.rilis(versi).await?)),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
