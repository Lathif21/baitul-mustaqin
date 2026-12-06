//! Fake port domisili di memori untuk tes unit use case (SAN-04).

use std::sync::Mutex;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{AlamatDomisili, DomisiliPindahan, DomisiliTerkini, RepositoriDomisili};

/// Satu baris riwayat domisili seperti di tabel `domisili`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisDomisili {
    pub id: String,
    pub santri_id: String,
    pub kode_desa: String,
    pub kode_kabkota: String,
    pub rt: Option<String>,
    pub berlaku_sejak: Tanggal,
    pub berlaku_sampai: Option<Tanggal>,
}

#[derive(Default)]
pub struct RepositoriDomisiliMemori {
    baris: Mutex<Vec<BarisDomisili>>,
}

impl RepositoriDomisiliMemori {
    /// Santri dengan satu domisili terkini di desa itu sejak tanggal itu.
    pub fn dengan_santri(santri_id: &str, kode_desa: &str, sejak: Tanggal) -> Self {
        let baris = BarisDomisili {
            id: "domisili-1".to_owned(),
            santri_id: santri_id.to_owned(),
            kode_desa: kode_desa.to_owned(),
            kode_kabkota: kode_desa[..4].to_owned(),
            rt: None,
            berlaku_sejak: sejak,
            berlaku_sampai: None,
        };
        Self {
            baris: Mutex::new(vec![baris]),
        }
    }

    pub fn riwayat(&self) -> Vec<BarisDomisili> {
        self.baris.lock().unwrap().clone()
    }
}

impl RepositoriDomisili for &RepositoriDomisiliMemori {
    async fn terkini(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<DomisiliTerkini>, GalatPenyimpanan> {
        let semua = self.baris.lock().unwrap();
        let terkini = semua
            .iter()
            .find(|b| b.santri_id == santri_id && b.berlaku_sampai.is_none());
        Ok(terkini
            .map(terkini_dari)
            .filter(|d| cakupan.is_mencakup(&d.kode_kabkota)))
    }

    async fn pindah(&self, pindahan: &DomisiliPindahan) -> Result<(), GalatPenyimpanan> {
        let mut semua = self.baris.lock().unwrap();
        for lama in semua.iter_mut().filter(|b| b.id == pindahan.lama_id) {
            lama.berlaku_sampai = Some(pindahan.lama_berlaku_sampai);
        }
        let id = format!("domisili-{}", semua.len() + 1);
        let baris = baris_dari(id, &pindahan.santri_id, &pindahan.baru);
        semua.push(BarisDomisili {
            berlaku_sejak: pindahan.berlaku_sejak,
            ..baris
        });
        Ok(())
    }

    async fn koreksi(
        &self,
        domisili_id: &str,
        alamat: &AlamatDomisili,
    ) -> Result<(), GalatPenyimpanan> {
        let mut semua = self.baris.lock().unwrap();
        for baris in semua.iter_mut().filter(|b| b.id == domisili_id) {
            let baru = baris_dari(baris.id.clone(), &baris.santri_id, alamat);
            *baris = BarisDomisili {
                berlaku_sejak: baris.berlaku_sejak,
                ..baru
            };
        }
        Ok(())
    }
}

fn terkini_dari(baris: &BarisDomisili) -> DomisiliTerkini {
    DomisiliTerkini {
        id: baris.id.clone(),
        kode_kabkota: KodeWilayah::dari(&baris.kode_kabkota).unwrap(),
        berlaku_sejak: baris.berlaku_sejak,
    }
}

/// Baris terkini dengan alamat itu; tanggal berlaku diisi pemanggil.
fn baris_dari(id: String, santri_id: &str, alamat: &AlamatDomisili) -> BarisDomisili {
    BarisDomisili {
        id,
        santri_id: santri_id.to_owned(),
        kode_desa: alamat.kode_desa.nilai().to_owned(),
        kode_kabkota: alamat.kode_kabkota.nilai().to_owned(),
        rt: alamat.alamat.rt.clone(),
        berlaku_sejak: Tanggal::dari(1970, 1, 1).unwrap(),
        berlaku_sampai: None,
    }
}
