//! Gudang rilis di memori untuk tes use case pembaruan pos.

use crate::bersama::GalatPenyimpanan;

use super::domain::{GudangRilis, RilisPos, VersiPos};

#[derive(Default)]
pub struct GudangRilisMemori {
    pub rilis: Vec<RilisPos>,
}

impl GudangRilis for &GudangRilisMemori {
    async fn versi_tersedia(&self) -> Result<Vec<VersiPos>, GalatPenyimpanan> {
        Ok(self.rilis.iter().map(|rilis| rilis.versi).collect())
    }

    async fn rilis(&self, versi: VersiPos) -> Result<RilisPos, GalatPenyimpanan> {
        let rilis = self.rilis.iter().find(|rilis| rilis.versi == versi);
        rilis
            .cloned()
            .ok_or_else(|| GalatPenyimpanan::dari("rilis tidak ada"))
    }
}
