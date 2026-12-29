//! Kedatangan aktif di beranda: peringatan 6 minggu (KED-05) dan jumlah santri di pondok (D-68),
//! keduanya dalam cakupan pengguna (D-55).

use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::{
    KedatanganEnamMinggu, RepositoriBerandaKedatangan, peringatan_enam_minggu,
};

pub struct LihatPeringatanEnamMinggu<R> {
    repositori: R,
}

impl<R: RepositoriBerandaKedatangan> LihatPeringatanEnamMinggu<R> {
    pub fn new(repositori: R) -> Self {
        Self { repositori }
    }

    /// Santri yang besok atau sudah mencapai 6 minggu, yang paling lama di pondok lebih dulu.
    pub async fn jalankan(
        &self,
        sekarang: SystemTime,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<KedatanganEnamMinggu>, GalatPenyimpanan> {
        let mut di_pondok = self.repositori.di_pondok(cakupan).await?;
        di_pondok.sort_by_key(|kedatangan| kedatangan.waktu_masuk);
        let hasil = di_pondok.into_iter().filter_map(|kedatangan| {
            let peringatan = peringatan_enam_minggu(kedatangan.waktu_masuk, sekarang)?;
            Some(KedatanganEnamMinggu {
                kedatangan,
                peringatan,
            })
        });
        Ok(hasil.collect())
    }
}

pub struct HitungKedatanganAktif<R> {
    repositori: R,
}

impl<R: RepositoriBerandaKedatangan> HitungKedatanganAktif<R> {
    pub fn new(repositori: R) -> Self {
        Self { repositori }
    }

    pub async fn jalankan(&self, cakupan: &CakupanWilayah) -> Result<u64, GalatPenyimpanan> {
        self.repositori.jumlah_aktif(cakupan).await
    }
}

#[cfg(test)]
#[path = "beranda_tests.rs"]
mod tests;
