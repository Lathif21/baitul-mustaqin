//! Fake port impor di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    AntreanImpor, BarisTerbaca, BatchBaru, BatchImpor, LembarTidakTerbaca, PembacaLembar,
    PenyimpanFileImpor, RepositoriImpor, Sel, StatusBatch,
};

/// Lembar tetap: setiap isi file dibaca menjadi baris yang sama, atau ditolak.
pub struct LembarMemori(pub Result<Vec<Vec<Sel>>, LembarTidakTerbaca>);

impl PembacaLembar for &LembarMemori {
    fn baca(&self, _isi: &[u8]) -> Result<Vec<Vec<Sel>>, LembarTidakTerbaca> {
        self.0.clone()
    }
}

#[derive(Default)]
pub struct FileImporMemori {
    file: Mutex<HashMap<String, Vec<u8>>>,
}

impl FileImporMemori {
    pub fn ada(&self, path: &str) -> bool {
        self.file.lock().unwrap().contains_key(path)
    }

    pub fn jumlah(&self) -> usize {
        self.file.lock().unwrap().len()
    }
}

impl PenyimpanFileImpor for &FileImporMemori {
    async fn simpan(&self, isi: &[u8]) -> Result<String, GalatPenyimpanan> {
        let mut file = self.file.lock().unwrap();
        let path = format!("impor/{}", file.len() + 1);
        file.insert(path.clone(), isi.to_vec());
        Ok(path)
    }

    async fn baca(&self, path: &str) -> Result<Vec<u8>, GalatPenyimpanan> {
        let file = self.file.lock().unwrap();
        file.get(path)
            .cloned()
            .ok_or_else(|| GalatPenyimpanan::dari(laravel::Error::msg("file tidak ada")))
    }

    async fn hapus(&self, path: &str) -> Result<(), GalatPenyimpanan> {
        self.file.lock().unwrap().remove(path);
        Ok(())
    }
}

#[derive(Default)]
pub struct AntreanMemori {
    pub terkirim: Mutex<Vec<String>>,
    pub terkirim_simpan: Mutex<Vec<String>>,
}

impl AntreanImpor for &AntreanMemori {
    async fn kirim_baca(&self, batch_id: &str) -> Result<(), GalatPenyimpanan> {
        self.terkirim.lock().unwrap().push(batch_id.to_owned());
        Ok(())
    }

    async fn kirim_simpan(&self, batch_id: &str) -> Result<(), GalatPenyimpanan> {
        self.terkirim_simpan
            .lock()
            .unwrap()
            .push(batch_id.to_owned());
        Ok(())
    }
}

/// Batch tersimpan di memori beserta baris dan kemajuannya.
#[derive(Clone, Debug)]
pub struct BatchTersimpan {
    pub baru: BatchBaru,
    pub batch: BatchImpor,
    pub jumlah_baris: Option<u32>,
    pub baris_dibaca: u32,
    pub baris: Vec<BarisTerbaca>,
    pub alasan_gagal: Option<&'static str>,
}

#[derive(Default)]
pub struct RepositoriImporMemori {
    batch: Mutex<Vec<BatchTersimpan>>,
}

impl RepositoriImporMemori {
    pub fn tersimpan(&self, id: &str) -> Option<BatchTersimpan> {
        let semua = self.batch.lock().unwrap();
        semua.iter().find(|b| b.batch.id == id).cloned()
    }

    fn ubah(&self, id: &str, ubah: impl FnOnce(&mut BatchTersimpan)) {
        let mut semua = self.batch.lock().unwrap();
        if let Some(batch) = semua.iter_mut().find(|b| b.batch.id == id) {
            ubah(batch);
        }
    }
}

impl RepositoriImpor for &RepositoriImporMemori {
    async fn buat(&self, baru: &BatchBaru) -> Result<String, GalatPenyimpanan> {
        let mut semua = self.batch.lock().unwrap();
        let id = format!("batch-{}", semua.len() + 1);
        semua.push(BatchTersimpan {
            baru: baru.clone(),
            batch: BatchImpor {
                id: id.clone(),
                status: StatusBatch::Diproses,
                file_path: Some(baru.file_path.clone()),
            },
            jumlah_baris: None,
            baris_dibaca: 0,
            baris: Vec::new(),
            alasan_gagal: None,
        });
        Ok(id)
    }

    async fn batch(&self, id: &str) -> Result<Option<BatchImpor>, GalatPenyimpanan> {
        Ok(self.tersimpan(id).map(|b| b.batch))
    }

    async fn mulai_baca(&self, id: &str, jumlah_baris: u32) -> Result<(), GalatPenyimpanan> {
        self.ubah(id, |b| {
            b.baris.clear();
            b.jumlah_baris = Some(jumlah_baris);
            b.baris_dibaca = 0;
        });
        Ok(())
    }

    async fn simpan_baris(&self, id: &str, baris: &[BarisTerbaca]) -> Result<(), GalatPenyimpanan> {
        self.ubah(id, |b| {
            b.baris.extend_from_slice(baris);
            b.baris_dibaca += u32::try_from(baris.len()).unwrap();
        });
        Ok(())
    }

    async fn selesai_baca(&self, id: &str) -> Result<(), GalatPenyimpanan> {
        self.ubah(id, |b| b.batch.file_path = None);
        Ok(())
    }

    async fn gagal(&self, id: &str, alasan: &'static str) -> Result<(), GalatPenyimpanan> {
        self.ubah(id, |b| {
            b.batch.status = StatusBatch::Gagal;
            b.batch.file_path = None;
            b.alasan_gagal = Some(alasan);
        });
        Ok(())
    }
}

impl RepositoriImporMemori {
    /// File batch diunggah ulang ke path itu, seperti job yang diulang sebelum file dihapus.
    pub fn pulihkan_file(&self, id: &str, path: &str) {
        self.ubah(id, |b| b.batch.file_path = Some(path.to_owned()));
    }
}
