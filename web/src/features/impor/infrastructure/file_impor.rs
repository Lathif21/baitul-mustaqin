//! File unggahan impor di disk privat `local`, tanpa URL publik (PRIV-05).

use laravel::storage;

use crate::bersama::GalatPenyimpanan;
use crate::features::impor::domain::PenyimpanFileImpor;

const FOLDER_IMPOR: &str = "impor-data-lama";

/// Batas file unggahan (10 MB) juga dipakai saat membaca ulang di job.
const UKURAN_FILE_MAKS: u64 = 10 * 1024 * 1024;

pub struct PenyimpanFileImporDisk;

impl PenyimpanFileImpor for PenyimpanFileImporDisk {
    async fn simpan(&self, isi: &[u8]) -> Result<String, GalatPenyimpanan> {
        // Nama acak: nama file asli tidak dipakai di disk (PRIV-01).
        let path = format!("{FOLDER_IMPOR}/{}", laravel::str::uuid7());
        storage::put(&path, isi)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        Ok(path)
    }

    async fn baca(&self, path: &str) -> Result<Vec<u8>, GalatPenyimpanan> {
        let isi = storage::get_with_limit(path, UKURAN_FILE_MAKS)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        Ok(isi.to_vec())
    }

    async fn hapus(&self, path: &str) -> Result<(), GalatPenyimpanan> {
        storage::delete(path).await.map_err(GalatPenyimpanan::dari)
    }
}
