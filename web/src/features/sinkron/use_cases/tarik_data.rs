//! Aplikasi pos menarik data per tabel sejak cursor terakhirnya (OFF-03, D-78). Snapshot pertama
//! memakai permintaan yang sama tanpa cursor.

use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::sinkron::domain::{
    BATAS_HALAMAN, Cursor, HalamanTarik, JEDA_CURSOR, PermintaanTarik, SantriTunggal, SumberTarik,
    TabelTarik,
};

pub struct TarikData<S> {
    sumber: S,
    sekarang: SystemTime,
}

impl<S: SumberTarik> TarikData<S> {
    pub fn new(sumber: S, sekarang: SystemTime) -> Self {
        Self { sumber, sekarang }
    }

    pub async fn halaman(
        &self,
        tabel: TabelTarik,
        cursor: Option<Cursor>,
    ) -> Result<HalamanTarik, GalatPenyimpanan> {
        let sekarang = self.sekarang;
        let permintaan = PermintaanTarik {
            tabel,
            cursor,
            sebelum: sekarang.checked_sub(JEDA_CURSOR).unwrap_or(sekarang),
            batas: BATAS_HALAMAN,
        };
        let baris = self.sumber.halaman(&permintaan).await?;
        let is_selesai = baris.len() < BATAS_HALAMAN as usize;
        let cursor = baris.last().map(|akhir| akhir.cursor.clone());
        Ok(HalamanTarik {
            cursor: cursor.or(permintaan.cursor),
            baris: baris.into_iter().map(|satu| satu.json).collect(),
            is_selesai,
        })
    }

    pub async fn santri(&self, id: &str) -> Result<Option<SantriTunggal>, GalatPenyimpanan> {
        self.sumber.santri(id).await
    }

    pub async fn foto_santri(&self, id: &str) -> Result<Option<String>, GalatPenyimpanan> {
        self.sumber.foto_santri(id, self.sekarang).await
    }
}

#[cfg(test)]
#[path = "tarik_data_tests.rs"]
mod tests;
