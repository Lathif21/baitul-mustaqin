//! Fake port santri di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{GagalAmbilUrutan, RepositoriUrutanNomor, TanggalDaftar, URUTAN_TERAKHIR};

type Kunci = (TanggalDaftar, String);

#[derive(Default)]
pub struct UrutanNomorMemori {
    terakhir: Mutex<HashMap<Kunci, u16>>,
}

impl UrutanNomorMemori {
    /// Penghitung yang urutan terakhirnya untuk tanggal dan DPD itu sudah terpakai.
    pub fn dengan_terakhir(tanggal: &TanggalDaftar, kode_dpd: &KodeWilayah, terakhir: u16) -> Self {
        let kunci = (*tanggal, kode_dpd.nilai().to_owned());
        Self {
            terakhir: Mutex::new(HashMap::from([(kunci, terakhir)])),
        }
    }
}

impl RepositoriUrutanNomor for &UrutanNomorMemori {
    async fn ambil_berikutnya(
        &self,
        tanggal: &TanggalDaftar,
        kode_dpd: &KodeWilayah,
    ) -> Result<u16, GagalAmbilUrutan> {
        let mut semua = self.terakhir.lock().unwrap();
        let terakhir = semua
            .entry((*tanggal, kode_dpd.nilai().to_owned()))
            .or_insert(0);
        if *terakhir >= URUTAN_TERAKHIR {
            return Err(GagalAmbilUrutan::Habis);
        }
        *terakhir += 1;
        Ok(*terakhir)
    }
}
