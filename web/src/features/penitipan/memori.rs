//! Fake loker dan jenis barang untuk tes use case (TTP-05, D-77).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::JenisKelamin;

use super::domain::{
    GagalSimpanJenisBarang, GagalTambahLoker, LokerBaru, PengambilanPada, RepositoriJenisBarang,
    RepositoriJenisBarangPerangkat, RepositoriLoker, RepositoriPenitipan, RingkasanJenisBarang,
    RingkasanLoker, TitipanKedatangan,
};

#[derive(Default)]
pub struct RepositoriLokerMemori {
    loker: Mutex<Vec<RingkasanLoker>>,
}

impl RepositoriLoker for &RepositoriLokerMemori {
    async fn daftar(&self) -> Result<Vec<RingkasanLoker>, GalatPenyimpanan> {
        Ok(self.loker.lock().unwrap().clone())
    }

    async fn nomor_terakhir(&self, jenis_kelamin: JenisKelamin) -> Result<u32, GalatPenyimpanan> {
        let semua = self.loker.lock().unwrap();
        let sejenis = semua
            .iter()
            .filter(|loker| loker.jenis_kelamin == jenis_kelamin);
        Ok(sejenis
            .map(|loker| loker.kode[3..].parse::<u32>().unwrap())
            .max()
            .unwrap_or(0))
    }

    async fn tambah(&self, baru: &LokerBaru) -> Result<String, GagalTambahLoker> {
        let mut semua = self.loker.lock().unwrap();
        if semua.iter().any(|loker| loker.kode == baru.kode) {
            return Err(GagalTambahLoker::KodeSudahAda);
        }
        let id = format!("loker-{}", semua.len() + 1);
        semua.push(RingkasanLoker {
            id: id.clone(),
            kode: baru.kode.clone(),
            jenis_kelamin: baru.jenis_kelamin,
            penitipan_aktif: 0,
        });
        Ok(id)
    }
}

#[derive(Default)]
pub struct RepositoriJenisBarangMemori {
    jenis: Mutex<Vec<RingkasanJenisBarang>>,
    /// ID perangkat → ID jenis di server.
    alias: Mutex<Vec<(String, String)>>,
}

impl RepositoriJenisBarangMemori {
    fn is_nama_dipakai(semua: &[RingkasanJenisBarang], nama: &str, kecuali: Option<&str>) -> bool {
        semua.iter().any(|jenis| {
            jenis.nama.to_lowercase() == nama.to_lowercase() && Some(jenis.id.as_str()) != kecuali
        })
    }
}

impl RepositoriJenisBarang for &RepositoriJenisBarangMemori {
    async fn daftar(&self) -> Result<Vec<RingkasanJenisBarang>, GalatPenyimpanan> {
        Ok(self.jenis.lock().unwrap().clone())
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanJenisBarang>, GalatPenyimpanan> {
        let semua = self.jenis.lock().unwrap();
        Ok(semua.iter().find(|jenis| jenis.id == id).cloned())
    }

    async fn buat(&self, nama: &str) -> Result<String, GagalSimpanJenisBarang> {
        let mut semua = self.jenis.lock().unwrap();
        if RepositoriJenisBarangMemori::is_nama_dipakai(&semua, nama, None) {
            return Err(GagalSimpanJenisBarang::NamaSudahAda);
        }
        let id = format!("jenis-{}", semua.len() + 1);
        let nama = nama.to_owned();
        semua.push(RingkasanJenisBarang {
            id: id.clone(),
            nama,
        });
        Ok(id)
    }

    async fn ganti_nama(&self, id: &str, nama: &str) -> Result<(), GagalSimpanJenisBarang> {
        let mut semua = self.jenis.lock().unwrap();
        if RepositoriJenisBarangMemori::is_nama_dipakai(&semua, nama, Some(id)) {
            return Err(GagalSimpanJenisBarang::NamaSudahAda);
        }
        let jenis = semua.iter_mut().find(|jenis| jenis.id == id);
        let jenis = jenis.ok_or(GagalSimpanJenisBarang::TidakDitemukan)?;
        nama.clone_into(&mut jenis.nama);
        Ok(())
    }
}

impl RepositoriJenisBarangPerangkat for &RepositoriJenisBarangMemori {
    async fn id_server(&self, id_perangkat: &str) -> Result<Option<String>, GalatPenyimpanan> {
        if self
            .jenis
            .lock()
            .unwrap()
            .iter()
            .any(|jenis| jenis.id == id_perangkat)
        {
            return Ok(Some(id_perangkat.to_owned()));
        }
        let alias = self.alias.lock().unwrap();
        let tujuan = alias.iter().find(|(id, _)| id == id_perangkat);
        Ok(tujuan.map(|(_, jenis_barang_id)| jenis_barang_id.clone()))
    }

    async fn temukan_nama(&self, nama: &str) -> Result<Option<String>, GalatPenyimpanan> {
        let semua = self.jenis.lock().unwrap();
        let sama = semua
            .iter()
            .find(|jenis| jenis.nama.to_lowercase() == nama.to_lowercase());
        Ok(sama.map(|jenis| jenis.id.clone()))
    }

    async fn buat_dengan_id(
        &self,
        jenis: &RingkasanJenisBarang,
    ) -> Result<(), GagalSimpanJenisBarang> {
        let mut semua = self.jenis.lock().unwrap();
        if RepositoriJenisBarangMemori::is_nama_dipakai(&semua, &jenis.nama, None) {
            return Err(GagalSimpanJenisBarang::NamaSudahAda);
        }
        semua.push(jenis.clone());
        Ok(())
    }

    async fn tambah_alias(
        &self,
        id_perangkat: &str,
        jenis_barang_id: &str,
    ) -> Result<(), GalatPenyimpanan> {
        let alias = (id_perangkat.to_owned(), jenis_barang_id.to_owned());
        self.alias.lock().unwrap().push(alias);
        Ok(())
    }
}

/// Penitipan tersimpan: penitipan beserta kedatangannya, dan waktu ambil bila sudah diambil.
#[derive(Default)]
pub struct RepositoriPenitipanMemori {
    pub loker: Vec<(String, JenisKelamin)>,
    pub titipan: Mutex<Vec<(TitipanKedatangan, Option<PengambilanPada>)>>,
}

impl RepositoriPenitipan for &RepositoriPenitipanMemori {
    async fn jenis_kelamin_loker(
        &self,
        loker_id: &str,
    ) -> Result<Option<JenisKelamin>, GalatPenyimpanan> {
        let loker = self.loker.iter().find(|(id, _)| id == loker_id);
        Ok(loker.map(|(_, jenis)| *jenis))
    }

    async fn is_kode_tanda_terima_dipakai(&self, kode: &str) -> Result<bool, GalatPenyimpanan> {
        let titipan = self.titipan.lock().unwrap();
        Ok(titipan
            .iter()
            .any(|(satu, _)| satu.penitipan.kode_tanda_terima == kode))
    }

    async fn simpan(&self, titipan: &TitipanKedatangan) -> Result<(), GalatPenyimpanan> {
        self.titipan.lock().unwrap().push((titipan.clone(), None));
        Ok(())
    }

    async fn aktif_untuk(&self, kedatangan_id: &str) -> Result<Option<String>, GalatPenyimpanan> {
        let titipan = self.titipan.lock().unwrap();
        let aktif = titipan
            .iter()
            .find(|(satu, ambil)| satu.kedatangan_id == kedatangan_id && ambil.is_none());
        Ok(aktif.map(|(satu, _)| satu.penitipan.id.clone()))
    }

    async fn ambil(&self, pengambilan: &PengambilanPada) -> Result<(), GalatPenyimpanan> {
        let mut titipan = self.titipan.lock().unwrap();
        let id = &pengambilan.pengambilan.penitipan_id;
        let satu = titipan
            .iter_mut()
            .find(|(satu, _)| &satu.penitipan.id == id);
        if let Some((_, ambil)) = satu {
            *ambil = Some(pengambilan.clone());
        }
        Ok(())
    }
}
