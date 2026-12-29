//! Fake sinkronisasi untuk tes use case (OFF-02, OFF-03).

use std::sync::Mutex;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::{ScanKeluarBaru, ScanMasukBaru};

use super::domain::{
    AksiPerangkat, BarisTarik, HasilAksi, JenisBarangBaru, PemeriksaPengguna, PenanganJenisBarang,
    PenanganKedatangan, PermintaanTarik, RepositoriAksi, SantriTunggal, SumberTarik,
};

/// Sumber dengan baris yang sudah disiapkan tes; mencatat permintaan terakhir.
#[derive(Default)]
pub struct SumberTarikMemori {
    pub baris: Vec<BarisTarik>,
    pub permintaan: Mutex<Option<PermintaanTarik>>,
}

impl SumberTarik for &SumberTarikMemori {
    async fn halaman(
        &self,
        permintaan: &PermintaanTarik,
    ) -> Result<Vec<BarisTarik>, GalatPenyimpanan> {
        *self.permintaan.lock().unwrap() = Some(permintaan.clone());
        Ok(self.baris.clone())
    }

    async fn santri(&self, _id: &str) -> Result<Option<SantriTunggal>, GalatPenyimpanan> {
        Ok(None)
    }

    async fn foto_santri(
        &self,
        _id: &str,
        _sekarang: SystemTime,
    ) -> Result<Option<String>, GalatPenyimpanan> {
        Ok(None)
    }
}

#[derive(Default)]
pub struct RepositoriAksiMemori {
    pub tersimpan: Mutex<Vec<(AksiPerangkat, HasilAksi)>>,
}

impl RepositoriAksi for &RepositoriAksiMemori {
    async fn hasil_tersimpan(&self, id: &str) -> Result<Option<HasilAksi>, GalatPenyimpanan> {
        let tersimpan = self.tersimpan.lock().unwrap();
        let sama = tersimpan.iter().find(|(aksi, _)| aksi.id == id);
        Ok(sama.map(|(_, hasil)| hasil.clone()))
    }

    async fn simpan(
        &self,
        aksi: &AksiPerangkat,
        hasil: &HasilAksi,
    ) -> Result<(), GalatPenyimpanan> {
        let baris = (aksi.clone(), hasil.clone());
        self.tersimpan.lock().unwrap().push(baris);
        Ok(())
    }
}

/// Pengguna yang dianggap Admin aktif.
pub struct PemeriksaPenggunaMemori {
    pub admin_aktif: Vec<String>,
}

impl PemeriksaPengguna for &PemeriksaPenggunaMemori {
    async fn is_admin_aktif(&self, pengguna_id: &str) -> Result<bool, GalatPenyimpanan> {
        Ok(self.admin_aktif.iter().any(|id| id == pengguna_id))
    }
}

/// Mencatat jenis barang yang diminta dan membalas ID yang sama.
#[derive(Default)]
pub struct PenanganJenisBarangMemori {
    pub diminta: Mutex<Vec<String>>,
}

impl PenanganJenisBarang for &PenanganJenisBarangMemori {
    async fn satukan(
        &self,
        _aksi: &AksiPerangkat,
        jenis: &JenisBarangBaru,
    ) -> Result<HasilAksi, GalatPenyimpanan> {
        let id = jenis.jenis_barang_id.clone();
        self.diminta.lock().unwrap().push(id.clone());
        Ok(HasilAksi::Diterima {
            jenis_barang_id: Some(id),
        })
    }
}

/// Mencatat ID kedatangan per aksi scan dan membalas diterima.
#[derive(Default)]
pub struct PenanganKedatanganMemori {
    pub masuk: Mutex<Vec<String>>,
    pub keluar: Mutex<Vec<String>>,
}

impl PenanganKedatangan for &PenanganKedatanganMemori {
    async fn scan_masuk(
        &self,
        _aksi: &AksiPerangkat,
        data: &ScanMasukBaru,
    ) -> Result<HasilAksi, GalatPenyimpanan> {
        self.masuk.lock().unwrap().push(data.kedatangan_id.clone());
        Ok(HasilAksi::Diterima {
            jenis_barang_id: None,
        })
    }

    async fn scan_keluar(
        &self,
        _aksi: &AksiPerangkat,
        data: &ScanKeluarBaru,
    ) -> Result<HasilAksi, GalatPenyimpanan> {
        self.keluar.lock().unwrap().push(data.kedatangan_id.clone());
        Ok(HasilAksi::Diterima {
            jenis_barang_id: None,
        })
    }
}
