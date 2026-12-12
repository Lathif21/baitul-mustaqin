//! Fake kamar untuk tes use case (KMR-01).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{DataKamar, GagalSimpanKamar, RepositoriKamar, RingkasanKamar};

#[derive(Default)]
pub struct RepositoriKamarMemori {
    kamar: Mutex<Vec<RingkasanKamar>>,
}

impl RepositoriKamarMemori {
    fn is_nomor_dipakai(semua: &[RingkasanKamar], nomor: &str, kecuali: Option<&str>) -> bool {
        semua.iter().any(|kamar| {
            kamar.nomor.to_lowercase() == nomor.to_lowercase() && Some(kamar.id.as_str()) != kecuali
        })
    }

    fn ubah_satu(
        &self,
        id: &str,
        ubah: impl FnOnce(&mut RingkasanKamar),
    ) -> Result<(), GagalSimpanKamar> {
        let mut semua = self.kamar.lock().unwrap();
        let kamar = semua.iter_mut().find(|kamar| kamar.id == id);
        kamar.map(ubah).ok_or(GagalSimpanKamar::TidakDitemukan)
    }
}

impl RepositoriKamar for &RepositoriKamarMemori {
    async fn daftar(&self) -> Result<Vec<RingkasanKamar>, GalatPenyimpanan> {
        Ok(self.kamar.lock().unwrap().clone())
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanKamar>, GalatPenyimpanan> {
        let semua = self.kamar.lock().unwrap();
        Ok(semua.iter().find(|kamar| kamar.id == id).cloned())
    }

    async fn buat(&self, data: &DataKamar) -> Result<String, GagalSimpanKamar> {
        let mut semua = self.kamar.lock().unwrap();
        if RepositoriKamarMemori::is_nomor_dipakai(&semua, &data.nomor, None) {
            return Err(GagalSimpanKamar::NomorSudahAda);
        }
        let id = format!("kamar-{}", semua.len() + 1);
        semua.push(RingkasanKamar {
            id: id.clone(),
            nomor: data.nomor.clone(),
            jenis_kelamin: data.jenis_kelamin,
            is_aktif: true,
        });
        Ok(id)
    }

    async fn ubah(&self, id: &str, data: &DataKamar) -> Result<(), GagalSimpanKamar> {
        let dipakai = {
            let semua = self.kamar.lock().unwrap();
            RepositoriKamarMemori::is_nomor_dipakai(&semua, &data.nomor, Some(id))
        };
        if dipakai {
            return Err(GagalSimpanKamar::NomorSudahAda);
        }
        self.ubah_satu(id, |kamar| {
            kamar.nomor.clone_from(&data.nomor);
            kamar.jenis_kelamin = data.jenis_kelamin;
        })
    }

    async fn nonaktifkan(&self, id: &str) -> Result<(), GagalSimpanKamar> {
        self.ubah_satu(id, |kamar| kamar.is_aktif = false)
    }

    async fn aktifkan(&self, id: &str) -> Result<(), GagalSimpanKamar> {
        self.ubah_satu(id, |kamar| kamar.is_aktif = true)
    }
}
