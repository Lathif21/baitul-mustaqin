//! Fake kedatangan untuk tes use case scan masuk dan scan keluar.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::JenisKelamin;

use super::domain::{
    KeadaanMasuk, KedatanganAktif, KedatanganKeluar, KedatanganMasuk, RepositoriKedatangan,
};

#[derive(Default)]
pub struct RepositoriKedatanganMemori {
    pub santri: Vec<(String, KeadaanMasuk)>,
    pub kamar: Vec<(String, JenisKelamin)>,
    pub masuk: Mutex<Vec<KedatanganMasuk>>,
    pub keluar: Mutex<Vec<KedatanganKeluar>>,
}

impl RepositoriKedatangan for &RepositoriKedatanganMemori {
    async fn keadaan_masuk(
        &self,
        santri_id: &str,
    ) -> Result<Option<KeadaanMasuk>, GalatPenyimpanan> {
        let santri = self.santri.iter().find(|(id, _)| id == santri_id);
        Ok(santri.map(|(_, keadaan)| keadaan.clone()))
    }

    async fn jenis_kelamin_kamar(
        &self,
        kamar_id: &str,
    ) -> Result<Option<JenisKelamin>, GalatPenyimpanan> {
        let kamar = self.kamar.iter().find(|(id, _)| id == kamar_id);
        Ok(kamar.map(|(_, jenis)| *jenis))
    }

    async fn simpan_masuk(&self, kedatangan: &KedatanganMasuk) -> Result<(), GalatPenyimpanan> {
        self.masuk.lock().unwrap().push(kedatangan.clone());
        Ok(())
    }

    async fn aktif(
        &self,
        kedatangan_id: &str,
    ) -> Result<Option<KedatanganAktif>, GalatPenyimpanan> {
        let keluar = self.keluar.lock().unwrap();
        if keluar.iter().any(|satu| satu.id == kedatangan_id) {
            return Ok(None);
        }
        let masuk = self.masuk.lock().unwrap();
        let aktif = masuk.iter().find(|satu| satu.id == kedatangan_id);
        Ok(aktif.map(|satu| KedatanganAktif {
            id: satu.id.clone(),
            waktu_masuk: satu.waktu_masuk,
        }))
    }

    async fn simpan_keluar(&self, kedatangan: &KedatanganKeluar) -> Result<(), GalatPenyimpanan> {
        self.keluar.lock().unwrap().push(kedatangan.clone());
        Ok(())
    }
}
