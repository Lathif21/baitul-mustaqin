//! Admin melihat, menambah, dan mengganti nama jenis barang (TTP-01, D-77). Setiap perubahan
//! dicatat di log dengan ID jenis barang saja.

use crate::bersama::GalatPenyimpanan;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::penitipan::domain::{
    GagalSimpanJenisBarang, RepositoriJenisBarang, RingkasanJenisBarang,
};

pub struct LihatJenisBarang<R> {
    jenis_barang: R,
}

impl<R: RepositoriJenisBarang> LihatJenisBarang<R> {
    pub fn new(jenis_barang: R) -> Self {
        Self { jenis_barang }
    }

    pub async fn daftar(&self) -> Result<Vec<RingkasanJenisBarang>, GalatPenyimpanan> {
        self.jenis_barang.daftar().await
    }

    pub async fn temukan(&self, id: &str) -> Result<RingkasanJenisBarang, GagalSimpanJenisBarang> {
        let jenis = self.jenis_barang.temukan(id).await?;
        jenis.ok_or(GagalSimpanJenisBarang::TidakDitemukan)
    }
}

pub struct KelolaJenisBarang<R, L> {
    jenis_barang: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriJenisBarang, L: PencatatAktivitas> KelolaJenisBarang<R, L> {
    pub fn new(jenis_barang: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            jenis_barang,
            log,
            konteks,
        }
    }

    pub async fn buat(&self, nama: &str) -> Result<String, GagalSimpanJenisBarang> {
        let id = self.jenis_barang.buat(nama).await?;
        self.catat(Aksi::JenisBarangDibuat, &id).await?;
        Ok(id)
    }

    pub async fn ganti_nama(&self, id: &str, nama: &str) -> Result<(), GagalSimpanJenisBarang> {
        self.jenis_barang.ganti_nama(id, nama).await?;
        self.catat(Aksi::JenisBarangDiubah, id).await
    }

    async fn catat(&self, aksi: Aksi, id: &str) -> Result<(), GagalSimpanJenisBarang> {
        let entri = EntriLog::baru(&self.konteks, aksi, Some(Entitas::jenis_barang(id)));
        Ok(self.log.catat(&entri).await?)
    }
}

#[cfg(test)]
#[path = "jenis_barang_tests.rs"]
mod tests;
