//! Fake isi kartu untuk tes use case (KRT-01). Cakupan tidak disaring di sini; tes fitur
//! memeriksanya di PostgreSQL.

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;

use super::domain::{IsiKartu, RepositoriKartu};

#[derive(Default)]
pub struct RepositoriKartuMemori {
    pub kartu: Vec<IsiKartu>,
}

impl RepositoriKartu for &RepositoriKartuMemori {
    async fn isi(
        &self,
        santri_id: &str,
        _cakupan: &CakupanWilayah,
    ) -> Result<Option<IsiKartu>, GalatPenyimpanan> {
        let kartu = self.kartu.iter().find(|kartu| kartu.santri_id == santri_id);
        Ok(kartu.cloned())
    }
}
