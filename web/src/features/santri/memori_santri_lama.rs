//! Fake penyimpanan santri data lama di memori untuk tes use case impor (IMP-04 s.d. IMP-07).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    GagalSimpanSantri, KunciSantriLama, RepositoriSantriLama, SantriLamaAda, SantriLamaBaru,
};

/// Santri ke-n tersimpan dengan ID `santri-n`.
#[derive(Default)]
pub struct SantriLamaMemori {
    pub tersimpan: Mutex<Vec<SantriLamaBaru>>,
    /// NIK yang sudah dipakai santri lain: menyimpannya ditolak seperti indeks unik (NIK-02).
    pub nik_terpakai: Vec<String>,
}

impl SantriLamaMemori {
    pub fn dengan_nik_terpakai(nik: &str) -> Self {
        Self {
            nik_terpakai: vec![nik.to_owned()],
            ..Self::default()
        }
    }

    pub fn dengan_santri(santri: SantriLamaBaru) -> Self {
        Self {
            tersimpan: Mutex::new(vec![santri]),
            ..Self::default()
        }
    }

    pub fn semua(&self) -> Vec<SantriLamaBaru> {
        self.tersimpan.lock().unwrap().clone()
    }

    fn is_nik_terpakai(&self, santri: &SantriLamaBaru) -> bool {
        let nik = santri.nik.as_ref().map(|nik| nik.nilai().to_owned());
        nik.is_some_and(|nik| self.nik_terpakai.contains(&nik))
    }
}

fn kunci(santri: &SantriLamaBaru) -> KunciSantriLama {
    KunciSantriLama::dari(
        santri.nomor_lama.as_deref(),
        &santri.nama,
        santri.tanggal_lahir,
    )
}

/// Field kosong diisi dari data baru, seperti adaptor database.
fn lengkapi_dari(ada: &mut SantriLamaBaru, baru: &SantriLamaBaru) {
    ada.nomor = ada.nomor.take().or_else(|| baru.nomor.clone());
    ada.tempat_lahir = ada
        .tempat_lahir
        .take()
        .or_else(|| baru.tempat_lahir.clone());
    ada.tanggal_masuk_pertama = ada.tanggal_masuk_pertama.or(baru.tanggal_masuk_pertama);
    ada.nik = ada.nik.take().or_else(|| baru.nik.clone());
    if ada.jumlah_kedatangan_sebelumnya.is_none() {
        ada.jumlah_kedatangan_sebelumnya = baru.jumlah_kedatangan_sebelumnya;
        ada.perlu_cek_kedatangan = baru.perlu_cek_kedatangan;
    }
}

impl RepositoriSantriLama for &SantriLamaMemori {
    async fn simpan_lama(&self, santri: &SantriLamaBaru) -> Result<String, GagalSimpanSantri> {
        if self.is_nik_terpakai(santri) {
            return Err(GagalSimpanSantri::NikSudahDipakai);
        }
        let mut tersimpan = self.tersimpan.lock().unwrap();
        tersimpan.push(santri.clone());
        Ok(format!("santri-{}", tersimpan.len()))
    }

    async fn cari_sama(
        &self,
        dicari: &KunciSantriLama,
    ) -> Result<Option<SantriLamaAda>, GalatPenyimpanan> {
        let tersimpan = self.tersimpan.lock().unwrap();
        let ketemu = tersimpan.iter().position(|santri| &kunci(santri) == dicari);
        Ok(ketemu.map(|indeks| {
            let santri = &tersimpan[indeks];
            SantriLamaAda {
                id: format!("santri-{}", indeks + 1),
                kode_kabkota: santri.domisili.kode_kabkota.clone(),
                is_bernomor: santri.nomor.is_some(),
                is_ber_nik: santri.nik.is_some(),
            }
        }))
    }

    async fn lengkapi(&self, id: &str, santri: &SantriLamaBaru) -> Result<(), GagalSimpanSantri> {
        if self.is_nik_terpakai(santri) {
            return Err(GagalSimpanSantri::NikSudahDipakai);
        }
        let indeks: usize = id.trim_start_matches("santri-").parse().unwrap();
        let mut tersimpan = self.tersimpan.lock().unwrap();
        lengkapi_dari(&mut tersimpan[indeks - 1], santri);
        Ok(())
    }
}
