//! Fake port santri di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::features::wilayah::domain::KodeWilayah;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;

use super::domain::{
    GagalAmbilUrutan, GagalSimpanSantri, PenyimpanFoto, RepositoriSantri, RepositoriUrutanNomor,
    SantriBaru, URUTAN_TERAKHIR,
};

type Kunci = (Tanggal, String);

#[derive(Default)]
pub struct UrutanNomorMemori {
    terakhir: Mutex<HashMap<Kunci, u16>>,
}

impl UrutanNomorMemori {
    /// Penghitung yang urutan terakhirnya untuk tanggal dan DPD itu sudah terpakai.
    pub fn dengan_terakhir(tanggal: &Tanggal, kode_dpd: &KodeWilayah, terakhir: u16) -> Self {
        let kunci = (*tanggal, kode_dpd.nilai().to_owned());
        Self {
            terakhir: Mutex::new(HashMap::from([(kunci, terakhir)])),
        }
    }
}

impl RepositoriUrutanNomor for &UrutanNomorMemori {
    async fn ambil_berikutnya(
        &self,
        tanggal: &Tanggal,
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

/// Santri tersimpan di memori: ID, NIK, dan kab/kota domisili untuk cek cakupan foto.
#[derive(Default)]
pub struct RepositoriSantriMemori {
    tersimpan: Mutex<Vec<SantriTersimpan>>,
    gagal: Mutex<Option<GagalSimpanSantri>>,
}

pub struct SantriTersimpan {
    pub id: String,
    pub nomor: String,
    pub nik: String,
    pub dpd_pendaftar_id: Option<String>,
    pub foto_path: String,
    pub persetujuan_oleh: String,
    pub kode_kabkota: KodeWilayah,
    pub berlaku_sejak: Tanggal,
}

impl RepositoriSantriMemori {
    /// Simpan berikutnya gagal dengan galat itu, misalnya NIK yang didaftarkan bersamaan.
    pub fn gagal_dengan(galat: GagalSimpanSantri) -> Self {
        Self {
            gagal: Mutex::new(Some(galat)),
            ..Self::default()
        }
    }

    pub fn semua<T>(&self, ambil: impl Fn(&SantriTersimpan) -> T) -> Vec<T> {
        self.tersimpan.lock().unwrap().iter().map(ambil).collect()
    }
}

impl RepositoriSantri for &RepositoriSantriMemori {
    async fn simpan(&self, santri: &SantriBaru) -> Result<String, GagalSimpanSantri> {
        if let Some(galat) = self.gagal.lock().unwrap().take() {
            return Err(galat);
        }
        let mut semua = self.tersimpan.lock().unwrap();
        let id = format!("santri-{}", semua.len() + 1);
        semua.push(SantriTersimpan {
            id: id.clone(),
            nomor: santri.nomor.nilai().to_owned(),
            nik: santri.nik.nilai().to_owned(),
            dpd_pendaftar_id: santri.dpd_pendaftar_id.clone(),
            foto_path: santri.foto_path.clone(),
            persetujuan_oleh: santri.persetujuan.oleh.clone(),
            kode_kabkota: santri.domisili.kode_kabkota.clone(),
            berlaku_sejak: santri.domisili.berlaku_sejak,
        });
        Ok(id)
    }

    async fn path_foto(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<String>, GalatPenyimpanan> {
        let semua = self.tersimpan.lock().unwrap();
        let santri = semua.iter().find(|santri| santri.id == id);
        let santri = santri.filter(|santri| cakupan.is_mencakup(&santri.kode_kabkota));
        Ok(santri.map(|santri| santri.foto_path.clone()))
    }
}

/// File foto di memori: path yang masih ada.
#[derive(Default)]
pub struct PenyimpanFotoMemori {
    file: Mutex<Vec<String>>,
}

impl PenyimpanFotoMemori {
    pub fn path(&self) -> Vec<String> {
        self.file.lock().unwrap().clone()
    }
}

impl PenyimpanFoto for &PenyimpanFotoMemori {
    async fn simpan(&self, _isi: &[u8]) -> Result<String, GalatPenyimpanan> {
        let mut file = self.file.lock().unwrap();
        let path = format!("foto-santri/{}.jpg", file.len() + 1);
        file.push(path.clone());
        Ok(path)
    }

    async fn hapus(&self, path: &str) -> Result<(), GalatPenyimpanan> {
        self.file.lock().unwrap().retain(|ada| ada != path);
        Ok(())
    }
}
