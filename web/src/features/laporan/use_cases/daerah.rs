//! Ekspor Laporan Daerah (LAP-02, D-34, D-88): Admin untuk kab/kota mana saja, DPD untuk
//! kab/kotanya sendiri; periode boleh kosong.

use crate::features::akun::domain::CakupanWilayah;
use crate::features::laporan::domain::{
    Buku, FilterDaerah, KueriDaerah, Periode, RepositoriLaporanDaerah, buku_daerah,
};
use crate::features::log::domain::{KonteksAksi, PencatatAktivitas};

use super::GagalEkspor;
use super::catat::catat_ekspor;

pub struct EksporLaporanDaerah<R, L> {
    repositori: R,
    log: L,
    konteks: KonteksAksi,
}

/// Filter sudah diperiksa terhadap cakupan pengguna saat dibuat (`FilterDaerah::baru`).
pub struct PermintaanDaerah<'a> {
    pub filter: &'a FilterDaerah,
    pub periode: Option<Periode>,
    pub cakupan: &'a CakupanWilayah,
}

impl<R: RepositoriLaporanDaerah, L: PencatatAktivitas> EksporLaporanDaerah<R, L> {
    pub fn new(repositori: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            repositori,
            log,
            konteks,
        }
    }

    pub async fn jalankan(&self, permintaan: &PermintaanDaerah<'_>) -> Result<Buku, GagalEkspor> {
        let (filter, periode) = (permintaan.filter, permintaan.periode);
        let kueri = KueriDaerah {
            filter,
            rentang: periode.map(Periode::rentang),
            cakupan: permintaan.cakupan,
        };
        let santri = self.repositori.santri(&kueri).await?;
        let label = periode.map_or_else(|| "tanpa_rentang".to_owned(), Periode::label);
        let alasan = format!("laporan_daerah kabkota={} {label}", filter.kode().join(","));
        catat_ekspor(&self.log, &self.konteks, &alasan).await?;
        Ok(buku_daerah(&filter.label(), periode, &santri))
    }
}

#[cfg(test)]
#[path = "daerah_tests.rs"]
mod tests;
