//! Adaptor SQLite untuk scan masuk dan keluar, dan pembuat ID UUIDv7 perangkat.

mod baca;
mod baca_keluar;
mod tulis;
mod tulis_keluar;

use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use uuid::Uuid;

use super::domain::{
    JenisBarang, JenisKelamin, Kamar, KeadaanSantriLokal, KedatanganAktifLokal, LokerLokal,
    PembuatId, PenyimpananKedatangan, PenyimpananKeluar, RekamanJenisBarangBaru, RekamanScanKeluar,
    RekamanScanMasuk, kode_tanda_terima,
};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

pub struct PenyimpananKedatanganSqlite<'a> {
    pub database: &'a Mutex<Connection>,
}

impl PenyimpananKedatanganSqlite<'_> {
    fn koneksi(&self) -> Result<MutexGuard<'_, Connection>, GalatPenyimpanan> {
        self.database.lock().map_err(|_| GalatPenyimpanan::Terkunci)
    }
}

impl PenyimpananKedatangan for PenyimpananKedatanganSqlite<'_> {
    async fn keadaan_santri(
        &self,
        santri_id: &str,
    ) -> Result<Option<KeadaanSantriLokal>, GalatPenyimpanan> {
        baca::keadaan_santri(&*self.koneksi()?, santri_id)
    }

    async fn kamar(&self, jenis_kelamin: JenisKelamin) -> Result<Vec<Kamar>, GalatPenyimpanan> {
        baca::kamar(&*self.koneksi()?, jenis_kelamin)
    }

    async fn loker(
        &self,
        jenis_kelamin: JenisKelamin,
    ) -> Result<Vec<LokerLokal>, GalatPenyimpanan> {
        baca::loker(&*self.koneksi()?, jenis_kelamin)
    }

    async fn jenis_barang(&self) -> Result<Vec<JenisBarang>, GalatPenyimpanan> {
        baca::jenis_barang(&*self.koneksi()?)
    }

    async fn simpan_scan_masuk(&self, rekaman: &RekamanScanMasuk) -> Result<(), GalatPenyimpanan> {
        tulis::scan_masuk(&mut *self.koneksi()?, rekaman)
    }

    async fn simpan_jenis_barang_baru(
        &self,
        rekaman: &RekamanJenisBarangBaru,
    ) -> Result<(), GalatPenyimpanan> {
        tulis::jenis_barang_baru(&mut *self.koneksi()?, rekaman)
    }
}

impl PenyimpananKeluar for PenyimpananKedatanganSqlite<'_> {
    async fn kedatangan_aktif(
        &self,
        santri_id: &str,
    ) -> Result<Option<KedatanganAktifLokal>, GalatPenyimpanan> {
        baca_keluar::kedatangan_aktif(&*self.koneksi()?, santri_id)
    }

    async fn simpan_scan_keluar(
        &self,
        rekaman: &RekamanScanKeluar,
    ) -> Result<(), GalatPenyimpanan> {
        tulis_keluar::scan_keluar(&mut *self.koneksi()?, rekaman)
    }
}

/// UUIDv7 untuk ID aksi dan entitas buatan perangkat (03-data-model); kode tanda terima dari
/// 62 bit acaknya.
pub struct PembuatIdUuid;

impl PembuatId for PembuatIdUuid {
    fn id_baru(&self) -> String {
        Uuid::now_v7().to_string()
    }

    fn kode_tanda_terima(&self) -> String {
        let acak = Uuid::now_v7().as_u128() & u128::from(u64::MAX >> 2);
        kode_tanda_terima(u64::try_from(acak).unwrap_or(u64::MAX))
    }
}

#[cfg(test)]
mod keluar_tests;
#[cfg(test)]
mod tests;
