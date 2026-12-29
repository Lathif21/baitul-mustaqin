//! Palsu di memori untuk port kedatangan, dipakai tes use case.

use std::cell::Cell;
use std::sync::Mutex;

use crate::kedatangan::domain::{
    JenisBarang, JenisKelamin, Kamar, KeadaanSantriLokal, KedatanganAktifLokal, LokerLokal,
    PembuatId, PenyimpananKedatangan, PenyimpananKeluar, RekamanJenisBarangBaru, RekamanScanKeluar,
    RekamanScanMasuk,
};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

#[derive(Default)]
pub struct PenyimpananMemori {
    pub santri: Vec<KeadaanSantriLokal>,
    /// Kamar aktif beserta jenis kelaminnya.
    pub kamar: Vec<(JenisKelamin, Kamar)>,
    pub loker: Vec<(JenisKelamin, LokerLokal)>,
    pub jenis_barang: Mutex<Vec<JenisBarang>>,
    pub scan_masuk: Mutex<Vec<RekamanScanMasuk>>,
    pub jenis_barang_baru: Mutex<Vec<RekamanJenisBarangBaru>>,
    pub kedatangan: Vec<KedatanganAktifLokal>,
    pub scan_keluar: Mutex<Vec<RekamanScanKeluar>>,
}

fn sejenis<T: Clone>(daftar: &[(JenisKelamin, T)], jenis_kelamin: JenisKelamin) -> Vec<T> {
    daftar
        .iter()
        .filter(|(jk, _)| *jk == jenis_kelamin)
        .map(|(_, isi)| isi.clone())
        .collect()
}

impl PenyimpananKedatangan for &PenyimpananMemori {
    async fn keadaan_santri(
        &self,
        santri_id: &str,
    ) -> Result<Option<KeadaanSantriLokal>, GalatPenyimpanan> {
        Ok(self
            .santri
            .iter()
            .find(|s| s.santri_id == santri_id)
            .cloned())
    }

    async fn kamar(&self, jenis_kelamin: JenisKelamin) -> Result<Vec<Kamar>, GalatPenyimpanan> {
        Ok(sejenis(&self.kamar, jenis_kelamin))
    }

    async fn loker(
        &self,
        jenis_kelamin: JenisKelamin,
    ) -> Result<Vec<LokerLokal>, GalatPenyimpanan> {
        Ok(sejenis(&self.loker, jenis_kelamin))
    }

    async fn jenis_barang(&self) -> Result<Vec<JenisBarang>, GalatPenyimpanan> {
        Ok(self.jenis_barang.lock().unwrap().clone())
    }

    async fn simpan_scan_masuk(&self, rekaman: &RekamanScanMasuk) -> Result<(), GalatPenyimpanan> {
        self.scan_masuk.lock().unwrap().push(rekaman.clone());
        Ok(())
    }

    async fn simpan_jenis_barang_baru(
        &self,
        rekaman: &RekamanJenisBarangBaru,
    ) -> Result<(), GalatPenyimpanan> {
        self.jenis_barang
            .lock()
            .unwrap()
            .push(rekaman.jenis.clone());
        self.jenis_barang_baru.lock().unwrap().push(rekaman.clone());
        Ok(())
    }
}

impl PenyimpananKeluar for &PenyimpananMemori {
    async fn kedatangan_aktif(
        &self,
        santri_id: &str,
    ) -> Result<Option<KedatanganAktifLokal>, GalatPenyimpanan> {
        Ok(self
            .kedatangan
            .iter()
            .find(|k| k.santri_id == santri_id)
            .cloned())
    }

    async fn simpan_scan_keluar(
        &self,
        rekaman: &RekamanScanKeluar,
    ) -> Result<(), GalatPenyimpanan> {
        self.scan_keluar.lock().unwrap().push(rekaman.clone());
        Ok(())
    }
}

/// ID berurutan `id-1`, `id-2`, … dan kode tanda terima tetap.
#[derive(Default)]
pub struct PembuatUrut {
    urutan: Cell<u32>,
}

impl PembuatId for PembuatUrut {
    fn id_baru(&self) -> String {
        self.urutan.set(self.urutan.get() + 1);
        format!("id-{}", self.urutan.get())
    }

    fn kode_tanda_terima(&self) -> String {
        "TT-UJI23456".to_owned()
    }
}
