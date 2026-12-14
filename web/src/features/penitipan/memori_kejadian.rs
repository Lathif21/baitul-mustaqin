//! Fake kejadian penitipan untuk tes use case (TTP-04).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    KejadianBaru, KejadianTercatat, PenitipanUntukKejadian, RepositoriKejadianPenitipan,
};

#[derive(Default)]
pub struct KejadianMemori {
    pub penitipan: Vec<PenitipanUntukKejadian>,
    pub tersimpan: Mutex<Vec<KejadianBaru>>,
}

impl RepositoriKejadianPenitipan for &KejadianMemori {
    async fn temukan(
        &self,
        penitipan_id: &str,
    ) -> Result<Option<PenitipanUntukKejadian>, GalatPenyimpanan> {
        let penitipan = self.penitipan.iter().find(|p| p.id == penitipan_id);
        Ok(penitipan.cloned())
    }

    async fn kejadian(
        &self,
        _penitipan_id: &str,
    ) -> Result<Vec<KejadianTercatat>, GalatPenyimpanan> {
        Ok(Vec::new())
    }

    async fn simpan(&self, kejadian: &KejadianBaru) -> Result<(), GalatPenyimpanan> {
        self.tersimpan.lock().unwrap().push(kejadian.clone());
        Ok(())
    }
}
