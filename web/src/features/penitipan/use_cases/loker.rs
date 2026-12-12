//! Admin melihat loker putra dan putri dan menambah loker dengan nomor berikutnya (TTP-05,
//! D-77). Penambahan dicatat di log dengan ID loker saja.

use crate::bersama::GalatPenyimpanan;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::penitipan::domain::{
    GagalTambahLoker, RepositoriLoker, RingkasanLoker, kode_loker_berikutnya,
};
use crate::features::santri::domain::JenisKelamin;

pub struct LihatLoker<R> {
    loker: R,
}

impl<R: RepositoriLoker> LihatLoker<R> {
    pub fn new(loker: R) -> Self {
        Self { loker }
    }

    pub async fn daftar(&self) -> Result<Vec<RingkasanLoker>, GalatPenyimpanan> {
        self.loker.daftar().await
    }
}

pub struct TambahLoker<R, L> {
    loker: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriLoker, L: PencatatAktivitas> TambahLoker<R, L> {
    pub fn new(loker: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            loker,
            log,
            konteks,
        }
    }

    /// Kode loker yang ditambahkan, misalnya `PA-101`.
    pub async fn tambah(&self, jenis_kelamin: JenisKelamin) -> Result<String, GagalTambahLoker> {
        let terakhir = self.loker.nomor_terakhir(jenis_kelamin).await?;
        let baru = kode_loker_berikutnya(jenis_kelamin, terakhir);
        let id = self.loker.tambah(&baru).await?;
        let entri = EntriLog::baru(
            &self.konteks,
            Aksi::LokerDitambah,
            Some(Entitas::loker(&id)),
        );
        self.log.catat(&entri).await?;
        Ok(baru.kode)
    }
}

#[cfg(test)]
#[path = "loker_tests.rs"]
mod tests;
