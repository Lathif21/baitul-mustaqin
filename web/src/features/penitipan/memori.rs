//! Fake loker dan jenis barang untuk tes use case (TTP-05, D-77).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::JenisKelamin;

use super::domain::{
    GagalSimpanJenisBarang, GagalTambahLoker, LokerBaru, RepositoriJenisBarang, RepositoriLoker,
    RingkasanJenisBarang, RingkasanLoker,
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
