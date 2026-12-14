//! Fake koreksi kedatangan untuk tes use case (KED-04).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    GagalSimpanKoreksi, KedatanganUntukKoreksi, KoreksiBaru, KoreksiTercatat,
    RepositoriKoreksiKedatangan,
};

#[derive(Default)]
pub struct KoreksiMemori {
    pub kedatangan: Vec<KedatanganUntukKoreksi>,
    /// Bila benar, setiap penyimpanan ditolak karena tumpang tindih.
    pub is_tumpang_tindih: bool,
    pub tersimpan: Mutex<Vec<KoreksiBaru>>,
}

impl RepositoriKoreksiKedatangan for &KoreksiMemori {
    async fn temukan(
        &self,
        kedatangan_id: &str,
    ) -> Result<Option<KedatanganUntukKoreksi>, GalatPenyimpanan> {
        let kedatangan = self.kedatangan.iter().find(|k| k.id == kedatangan_id);
        Ok(kedatangan.cloned())
    }

    async fn riwayat_koreksi(
        &self,
        _kedatangan_id: &str,
    ) -> Result<Vec<KoreksiTercatat>, GalatPenyimpanan> {
        Ok(Vec::new())
    }

    async fn simpan(&self, koreksi: &KoreksiBaru) -> Result<(), GagalSimpanKoreksi> {
        if self.is_tumpang_tindih {
            return Err(GagalSimpanKoreksi::TumpangTindih);
        }
        self.tersimpan.lock().unwrap().push(koreksi.clone());
        Ok(())
    }
}
