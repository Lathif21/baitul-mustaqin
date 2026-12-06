//! Repositori wilayah di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{Kabkota, KodeWilayah, RepositoriWilayah, Tingkat, Wilayah};

#[derive(Default)]
pub struct RepositoriWilayahMemori {
    wilayah: Mutex<HashMap<KodeWilayah, Wilayah>>,
}

impl RepositoriWilayahMemori {
    pub fn jumlah(&self) -> usize {
        self.wilayah.lock().unwrap().len()
    }
}

impl RepositoriWilayah for &RepositoriWilayahMemori {
    async fn simpan_semua(&self, wilayah: &[Wilayah]) -> Result<(), GalatPenyimpanan> {
        let mut tersimpan = self.wilayah.lock().unwrap();
        for satu in wilayah {
            tersimpan.insert(satu.kode.clone(), satu.clone());
        }
        Ok(())
    }

    async fn temukan(&self, kode: &KodeWilayah) -> Result<Option<Wilayah>, GalatPenyimpanan> {
        Ok(self.wilayah.lock().unwrap().get(kode).cloned())
    }

    async fn daftar_anak(
        &self,
        induk: Option<&KodeWilayah>,
    ) -> Result<Vec<Wilayah>, GalatPenyimpanan> {
        let semua = self.wilayah.lock().unwrap();
        let mut anak: Vec<Wilayah> = semua
            .values()
            .filter(|wilayah| wilayah.kode.induk().as_ref() == induk)
            .cloned()
            .collect();
        anak.sort_by(|a, b| a.nama.cmp(&b.nama));
        Ok(anak)
    }

    async fn daftar_kabkota(&self) -> Result<Vec<Kabkota>, GalatPenyimpanan> {
        let semua = self.wilayah.lock().unwrap();
        let nama_induk = |kode: &KodeWilayah| {
            let induk = kode.induk()?;
            semua.get(&induk).map(|provinsi| provinsi.nama.clone())
        };
        let mut kabkota: Vec<Kabkota> = semua
            .values()
            .filter(|wilayah| wilayah.kode.tingkat() == Tingkat::Kabkota)
            .map(|wilayah| Kabkota {
                kode: wilayah.kode.clone(),
                nama: wilayah.nama.clone(),
                nama_provinsi: nama_induk(&wilayah.kode).unwrap_or_default(),
            })
            .collect();
        kabkota.sort_by(|a, b| (&a.nama_provinsi, &a.nama).cmp(&(&b.nama_provinsi, &b.nama)));
        Ok(kabkota)
    }
}
