use laravel::storage;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::PenyimpanFoto;

/// Folder foto di disk bawaan `local` (`storage/app/private`), yang tidak punya URL publik:
/// foto hanya keluar lewat endpoint yang memeriksa hak akses (PRIV-04).
pub const FOLDER_FOTO: &str = "foto-santri";

const AWALAN_PNG: &[u8] = &[0x89, b'P', b'N', b'G'];

pub struct PenyimpanFotoDisk;

impl PenyimpanFoto for PenyimpanFotoDisk {
    async fn simpan(&self, isi: &[u8]) -> Result<String, GalatPenyimpanan> {
        let ekstensi = if isi.starts_with(AWALAN_PNG) {
            "png"
        } else {
            "jpg"
        };
        // Nama acak: tidak membawa nama, NIK, atau nomor santri (PRIV-01).
        let path = format!("{FOLDER_FOTO}/{}.{ekstensi}", laravel::str::uuid7());
        storage::put(&path, isi)
            .await
            .map_err(GalatPenyimpanan::dari)?;
        Ok(path)
    }

    async fn hapus(&self, path: &str) -> Result<(), GalatPenyimpanan> {
        storage::delete(path).await.map_err(GalatPenyimpanan::dari)
    }
}
