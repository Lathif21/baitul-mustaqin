//! Periksa scan masuk (KED-01) lalu siapkan pilihan kamar, loker, dan jenis barang (TTP-01).

use jiff::Timestamp;
use serde::Serialize;

use super::{GagalKedatangan, periksa_aturan};
use crate::kedatangan::domain::{
    JenisBarang, JenisKelamin, Kamar, LokerLokal, PenyimpananKedatangan,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PilihanMasuk {
    pub kamar: Vec<Kamar>,
    pub loker: Vec<LokerLokal>,
    /// Loker sejenis yang kosong, atau yang paling sepi (D-30, aturan bersama).
    pub saran_loker_id: Option<String>,
    pub jenis_barang: Vec<JenisBarang>,
}

pub struct PeriksaScanMasuk<P> {
    penyimpanan: P,
}

impl<P: PenyimpananKedatangan> PeriksaScanMasuk<P> {
    pub fn new(penyimpanan: P) -> Self {
        Self { penyimpanan }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        waktu: Timestamp,
    ) -> Result<PilihanMasuk, GagalKedatangan> {
        let keadaan = self.penyimpanan.keadaan_santri(santri_id).await?;
        let (keadaan, _izin) = periksa_aturan(keadaan, waktu)?;
        let loker = self.penyimpanan.loker(keadaan.jenis_kelamin).await?;
        Ok(PilihanMasuk {
            kamar: self.penyimpanan.kamar(keadaan.jenis_kelamin).await?,
            saran_loker_id: saran_loker(keadaan.jenis_kelamin, &loker),
            loker,
            jenis_barang: self.penyimpanan.jenis_barang().await?,
        })
    }
}

fn saran_loker(jenis_kelamin: JenisKelamin, loker: &[LokerLokal]) -> Option<String> {
    let daftar: Vec<_> = loker
        .iter()
        .map(|satu| aturan::loker::Loker {
            kode: &satu.kode,
            jenis_kelamin,
            penitipan_aktif: satu.penitipan_aktif,
        })
        .collect();
    let kode = aturan::loker::saran_loker(jenis_kelamin, &daftar)?;
    loker
        .iter()
        .find(|satu| satu.kode == kode)
        .map(|satu| satu.id.clone())
}
