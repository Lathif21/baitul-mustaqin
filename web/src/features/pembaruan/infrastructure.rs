//! Rilis pos di disk privat `local`, satu folder per versi (D-98):
//! `pos-rilis/<versi>/pos-setup.exe`, `pos-setup.exe.sig`, dan `catatan.txt` (boleh tidak ada).

use laravel::storage;
use laravel::stream::TryStreamExt;

use crate::bersama::GalatPenyimpanan;
use crate::features::pembaruan::domain::{GudangRilis, RilisPos, VersiPos};

const FOLDER_RILIS: &str = "pos-rilis";

/// Jalur installer satu versi. Versi hanya berisi angka dan titik, jadi jalur tidak bisa keluar
/// dari folder rilis.
pub fn jalur_installer(versi: VersiPos) -> String {
    format!("{FOLDER_RILIS}/{versi}/pos-setup.exe")
}

fn jalur_tanda_tangan(versi: VersiPos) -> String {
    format!("{}.sig", jalur_installer(versi))
}

fn jalur_catatan(versi: VersiPos) -> String {
    format!("{FOLDER_RILIS}/{versi}/catatan.txt")
}

pub struct GudangRilisDisk;

impl GudangRilis for GudangRilisDisk {
    async fn versi_tersedia(&self) -> Result<Vec<VersiPos>, GalatPenyimpanan> {
        let mut lengkap = Vec::new();
        for versi in folder_versi().await? {
            if is_ada(&jalur_installer(versi)).await? && is_ada(&jalur_tanda_tangan(versi)).await? {
                lengkap.push(versi);
            }
        }
        Ok(lengkap)
    }

    async fn rilis(&self, versi: VersiPos) -> Result<RilisPos, GalatPenyimpanan> {
        let catatan = if is_ada(&jalur_catatan(versi)).await? {
            teks(&jalur_catatan(versi)).await?
        } else {
            String::new()
        };
        Ok(RilisPos {
            versi,
            tanda_tangan: teks(&jalur_tanda_tangan(versi)).await?.trim().to_owned(),
            catatan: catatan.trim().to_owned(),
        })
    }
}

/// Folder yang namanya versi sah; folder lain di dalam `pos-rilis` diabaikan.
async fn folder_versi() -> Result<Vec<VersiPos>, GalatPenyimpanan> {
    if !storage::directory_exists(FOLDER_RILIS)
        .await
        .map_err(GalatPenyimpanan::dari)?
    {
        return Ok(Vec::new());
    }
    let folder: Vec<String> = storage::directories(FOLDER_RILIS)
        .map_err(GalatPenyimpanan::dari)?
        .try_collect()
        .await
        .map_err(GalatPenyimpanan::dari)?;
    let nama = folder.iter().filter_map(|jalur| jalur.rsplit('/').next());
    Ok(nama.filter_map(VersiPos::dari_teks).collect())
}

async fn is_ada(jalur: &str) -> Result<bool, GalatPenyimpanan> {
    storage::exists(jalur).await.map_err(GalatPenyimpanan::dari)
}

async fn teks(jalur: &str) -> Result<String, GalatPenyimpanan> {
    let isi = storage::get(jalur).await.map_err(GalatPenyimpanan::dari)?;
    String::from_utf8(isi.to_vec()).map_err(GalatPenyimpanan::dari)
}
