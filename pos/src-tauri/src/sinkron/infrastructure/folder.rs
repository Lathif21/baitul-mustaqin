//! Foto santri di folder data aplikasi (PRIV-06): satu file per santri, bernama ID santri, dan
//! catatannya di tabel `foto_santri`.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use rusqlite::params;

use super::LokalSqlite;
use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::sinkron::domain::GagalSinkron;
use crate::sinkron::port::{FolderFoto, PenyimpananCatatanFoto};

type HasilLokal<T> = Result<T, GalatPenyimpanan>;

impl PenyimpananCatatanFoto for LokalSqlite<'_> {
    async fn santri_perlu_foto(&self) -> HasilLokal<Vec<String>> {
        let koneksi = self.koneksi()?;
        let mut perintah = koneksi.prepare(
            "SELECT santri_id FROM izin_aktif UNION SELECT santri_id FROM kedatangan_aktif",
        )?;
        let baris = perintah.query_map([], |r| r.get(0))?;
        Ok(baris.collect::<Result<_, _>>()?)
    }

    async fn catat_foto(&self, santri_id: &str, path: &str) -> HasilLokal<()> {
        let koneksi = self.koneksi()?;
        koneksi.execute(
            "INSERT INTO foto_santri (santri_id, file_path) VALUES (?1, ?2)
             ON CONFLICT (santri_id) DO UPDATE SET file_path = excluded.file_path",
            params![santri_id, path],
        )?;
        Ok(())
    }

    async fn hapus_catatan_foto(&self, santri_id: &str) -> HasilLokal<()> {
        let koneksi = self.koneksi()?;
        koneksi.execute("DELETE FROM foto_santri WHERE santri_id = ?1", [santri_id])?;
        Ok(())
    }
}

pub struct FolderFotoDisk {
    pub folder: PathBuf,
}

impl FolderFoto for FolderFotoDisk {
    fn daftar(&self) -> Result<Vec<String>, GagalSinkron> {
        let isi = match fs::read_dir(&self.folder) {
            Err(galat) if galat.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            hasil => hasil.map_err(galat_foto)?,
        };
        let nama = isi.filter_map(Result::ok).map(|file| file.file_name());
        let nama = nama.filter_map(|nama| nama.into_string().ok());
        Ok(nama.filter(|nama| nama_file(nama).is_ok()).collect())
    }

    fn tulis(&self, santri_id: &str, isi: &[u8]) -> Result<String, GagalSinkron> {
        fs::create_dir_all(&self.folder).map_err(galat_foto)?;
        let path = self.folder.join(nama_file(santri_id)?);
        fs::write(&path, isi).map_err(galat_foto)?;
        Ok(path.to_string_lossy().into_owned())
    }

    fn hapus(&self, santri_id: &str) -> Result<(), GagalSinkron> {
        match fs::remove_file(self.folder.join(nama_file(santri_id)?)) {
            Err(galat) if galat.kind() != ErrorKind::NotFound => Err(galat_foto(galat)),
            _ => Ok(()),
        }
    }
}

/// ID santri adalah UUID; selain itu ditolak agar nama file tidak keluar dari folder foto.
fn nama_file(santri_id: &str) -> Result<&str, GagalSinkron> {
    let is_uuid = !santri_id.is_empty()
        && santri_id
            .chars()
            .all(|huruf| huruf.is_ascii_hexdigit() || huruf == '-');
    if is_uuid {
        return Ok(santri_id);
    }
    Err(GagalSinkron::Foto("nama_file_tidak_sah".to_owned()))
}

fn galat_foto(galat: std::io::Error) -> GagalSinkron {
    GagalSinkron::Foto(galat.kind().to_string())
}
