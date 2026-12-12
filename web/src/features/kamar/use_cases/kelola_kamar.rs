//! Admin melihat, menambah, mengubah, dan menonaktifkan kamar (KMR-01, D-77). Setiap perubahan
//! dicatat di log atas nama Admin di `konteks`, dengan ID kamar saja.

use crate::bersama::GalatPenyimpanan;
use crate::features::kamar::domain::{
    DataKamar, GagalSimpanKamar, RepositoriKamar, RingkasanKamar,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

pub struct LihatKamar<R> {
    kamar: R,
}

impl<R: RepositoriKamar> LihatKamar<R> {
    pub fn new(kamar: R) -> Self {
        Self { kamar }
    }

    pub async fn daftar(&self) -> Result<Vec<RingkasanKamar>, GalatPenyimpanan> {
        self.kamar.daftar().await
    }

    pub async fn temukan(&self, id: &str) -> Result<RingkasanKamar, GagalSimpanKamar> {
        let kamar = self.kamar.temukan(id).await?;
        kamar.ok_or(GagalSimpanKamar::TidakDitemukan)
    }
}

pub struct KelolaKamar<R, L> {
    kamar: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriKamar, L: PencatatAktivitas> KelolaKamar<R, L> {
    pub fn new(kamar: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            kamar,
            log,
            konteks,
        }
    }

    pub async fn buat(&self, data: &DataKamar) -> Result<String, GagalSimpanKamar> {
        let id = self.kamar.buat(data).await?;
        self.catat(Aksi::KamarDibuat, &id).await?;
        Ok(id)
    }

    pub async fn ubah(&self, id: &str, data: &DataKamar) -> Result<(), GagalSimpanKamar> {
        self.kamar.ubah(id, data).await?;
        self.catat(Aksi::KamarDiubah, id).await
    }

    /// Kamar nonaktif tidak muncul di pilihan scan masuk (KMR-01).
    pub async fn nonaktifkan(&self, id: &str) -> Result<(), GagalSimpanKamar> {
        self.kamar.nonaktifkan(id).await?;
        self.catat(Aksi::KamarDinonaktifkan, id).await
    }

    pub async fn aktifkan(&self, id: &str) -> Result<(), GagalSimpanKamar> {
        self.kamar.aktifkan(id).await?;
        self.catat(Aksi::KamarDiaktifkan, id).await
    }

    async fn catat(&self, aksi: Aksi, id: &str) -> Result<(), GagalSimpanKamar> {
        let entri = EntriLog::baru(&self.konteks, aksi, Some(Entitas::kamar(id)));
        Ok(self.log.catat(&entri).await?)
    }
}

#[cfg(test)]
#[path = "kelola_kamar_tests.rs"]
mod tests;
