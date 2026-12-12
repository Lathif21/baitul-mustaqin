//! Fake perangkat dan pembuat token untuk tes use case (AUTH-05).

use std::sync::Mutex;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    HashToken, PembuatToken, PerangkatPos, RepositoriPerangkat, RingkasanPerangkat, TokenPerangkat,
};

struct PerangkatTersimpan {
    ringkasan: RingkasanPerangkat,
    hash: HashToken,
}

#[derive(Default)]
pub struct RepositoriPerangkatMemori {
    perangkat: Mutex<Vec<PerangkatTersimpan>>,
}

impl RepositoriPerangkatMemori {
    pub fn hash(&self, id: &str) -> HashToken {
        self.ubah(id, |tersimpan| tersimpan.hash.clone()).unwrap()
    }

    fn ubah<T>(&self, id: &str, ubah: impl FnOnce(&mut PerangkatTersimpan) -> T) -> Option<T> {
        let mut semua = self.perangkat.lock().unwrap();
        semua
            .iter_mut()
            .find(|tersimpan| tersimpan.ringkasan.id == id)
            .map(ubah)
    }
}

impl RepositoriPerangkat for &RepositoriPerangkatMemori {
    async fn daftarkan(&self, nama: &str, hash: &HashToken) -> Result<String, GalatPenyimpanan> {
        let mut semua = self.perangkat.lock().unwrap();
        let id = format!("perangkat-{}", semua.len() + 1);
        let ringkasan = RingkasanPerangkat {
            id: id.clone(),
            nama: nama.to_owned(),
            terakhir_sinkron_at: None,
            token_dicabut_at: None,
        };
        semua.push(PerangkatTersimpan {
            ringkasan,
            hash: hash.clone(),
        });
        Ok(id)
    }

    async fn daftar(&self) -> Result<Vec<RingkasanPerangkat>, GalatPenyimpanan> {
        let semua = self.perangkat.lock().unwrap();
        Ok(semua
            .iter()
            .map(|tersimpan| tersimpan.ringkasan.clone())
            .collect())
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanPerangkat>, GalatPenyimpanan> {
        Ok(self.ubah(id, |tersimpan| tersimpan.ringkasan.clone()))
    }

    async fn cabut_token(&self, id: &str, waktu: SystemTime) -> Result<bool, GalatPenyimpanan> {
        let dicabut = self.ubah(id, |tersimpan| {
            tersimpan.ringkasan.token_dicabut_at.get_or_insert(waktu);
        });
        Ok(dicabut.is_some())
    }

    async fn ganti_token(&self, id: &str, hash: &HashToken) -> Result<bool, GalatPenyimpanan> {
        let diganti = self.ubah(id, |tersimpan| {
            tersimpan.hash = hash.clone();
            tersimpan.ringkasan.token_dicabut_at = None;
        });
        Ok(diganti.is_some())
    }

    async fn kenali(&self, hash: &HashToken) -> Result<Option<PerangkatPos>, GalatPenyimpanan> {
        let semua = self.perangkat.lock().unwrap();
        let cocok = semua.iter().find(|tersimpan| {
            tersimpan.hash == *hash && tersimpan.ringkasan.token_dicabut_at.is_none()
        });
        Ok(cocok.map(|tersimpan| PerangkatPos {
            id: tersimpan.ringkasan.id.clone(),
            nama: tersimpan.ringkasan.nama.clone(),
        }))
    }

    async fn catat_sinkron(&self, id: &str, waktu: SystemTime) -> Result<(), GalatPenyimpanan> {
        self.ubah(id, |tersimpan| {
            tersimpan.ringkasan.terakhir_sinkron_at = Some(waktu)
        });
        Ok(())
    }
}

/// Token berurutan `token-sintetis-1`, `token-sintetis-2`, … agar tes bisa memakainya lagi.
#[derive(Default)]
pub struct PembuatTokenUrut {
    dibuat: Mutex<u32>,
}

impl PembuatToken for &PembuatTokenUrut {
    fn buat(&self) -> TokenPerangkat {
        let mut dibuat = self.dibuat.lock().unwrap();
        *dibuat += 1;
        TokenPerangkat::dari(format!("token-sintetis-{dibuat}"))
    }
}
