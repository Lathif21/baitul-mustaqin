//! Admin melihat kartu santri dan mencatat saat mencetaknya (KRT-01, OP-06). Log `kartu_dicetak`
//! dicatat saat Admin menekan Cetak, sebelum dialog cetak browser terbuka, dengan ID santri saja.

use crate::features::akun::domain::CakupanWilayah;
use crate::features::kartu::domain::{GagalKartu, IsiKartu, RepositoriKartu};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

pub struct LihatKartu<R> {
    kartu: R,
}

impl<R: RepositoriKartu> LihatKartu<R> {
    pub fn new(kartu: R) -> Self {
        Self { kartu }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<IsiKartu, GagalKartu> {
        let isi = self.kartu.isi(santri_id, cakupan).await?;
        isi.ok_or(GagalKartu::SantriTidakDitemukan)
    }
}

pub struct CatatCetakKartu<R, L> {
    kartu: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriKartu, L: PencatatAktivitas> CatatCetakKartu<R, L> {
    pub fn new(kartu: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            kartu,
            log,
            konteks,
        }
    }

    /// Kartu yang belum memenuhi syarat cetak ditolak tanpa log.
    pub async fn jalankan(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<(), GagalKartu> {
        let isi = self.kartu.isi(santri_id, cakupan).await?;
        let isi = isi.ok_or(GagalKartu::SantriTidakDitemukan)?;
        let alasan = isi.alasan_tidak_bisa_cetak();
        if !alasan.is_empty() {
            return Err(GagalKartu::TidakBisaCetak(alasan));
        }
        let entitas = Some(Entitas::santri(&isi.santri_id));
        let entri = EntriLog::baru(&self.konteks, Aksi::KartuDicetak, entitas);
        Ok(self.log.catat(&entri).await?)
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
