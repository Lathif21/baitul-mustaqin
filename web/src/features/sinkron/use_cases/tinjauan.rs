//! Daftar aksi pos yang ditolak dan penandaan sudah ditinjau (OFF-02, D-83).

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::sinkron::domain::{
    AksiDitolak, CatatanTidakSah, CatatanTinjau, FilterAksiPos, HalamanAksiPos, RepositoriTinjauan,
    TandaTinjau,
};

#[derive(Debug, thiserror::Error)]
pub enum GagalTinjauAksi {
    #[error("aksi tidak ditemukan")]
    AksiTidakDitemukan,
    #[error("aksi sudah ditinjau")]
    SudahDitinjau,
    #[error(transparent)]
    Catatan(#[from] CatatanTidakSah),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalTinjauAksi {
    fn kode(&self) -> &'static str {
        match self {
            Self::AksiTidakDitemukan => "aksi_tidak_ditemukan",
            Self::SudahDitinjau => "aksi_sudah_ditinjau",
            Self::Catatan(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Aksi pos yang ditolak dalam cakupan pengguna, satu tab per status tinjauan.
pub struct DaftarAksiPos<R> {
    tinjauan: R,
}

impl<R: RepositoriTinjauan> DaftarAksiPos<R> {
    pub fn new(tinjauan: R) -> Self {
        Self { tinjauan }
    }

    pub async fn jalankan(
        &self,
        filter: &FilterAksiPos,
        cakupan: &CakupanWilayah,
    ) -> Result<HalamanAksiPos, GalatPenyimpanan> {
        let filter = FilterAksiPos {
            halaman: filter.halaman.max(1),
            ..*filter
        };
        self.tinjauan.daftar(&filter, cakupan).await
    }

    /// Satu aksi yang ditolak atau sudah ditinjau dalam cakupan pengguna.
    pub async fn temukan(
        &self,
        aksi_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<AksiDitolak>, GalatPenyimpanan> {
        self.tinjauan.temukan(aksi_id, cakupan).await
    }
}

/// Jumlah aksi yang menunggu tinjauan, untuk menu dan beranda.
pub struct HitungPerluDitinjau<R> {
    tinjauan: R,
}

impl<R: RepositoriTinjauan> HitungPerluDitinjau<R> {
    pub fn new(tinjauan: R) -> Self {
        Self { tinjauan }
    }

    pub async fn jalankan(&self, cakupan: &CakupanWilayah) -> Result<u64, GalatPenyimpanan> {
        self.tinjauan.jumlah_perlu_ditinjau(cakupan).await
    }
}

/// Menandai aksi yang ditolak sudah ditinjau, bersama lognya, di dalam satu transaksi. Hanya
/// Admin yang meninjau (D-83), jadi aksi dicari tanpa batas wilayah.
pub struct TinjauAksi<R, L> {
    tinjauan: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriTinjauan, L: PencatatAktivitas> TinjauAksi<R, L> {
    pub fn new(tinjauan: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            tinjauan,
            log,
            konteks,
        }
    }

    pub async fn jalankan(&self, aksi_id: &str, catatan: &str) -> Result<(), GagalTinjauAksi> {
        let konteks = &self.konteks;
        let aksi = self.aksi_belum_ditinjau(aksi_id).await?;
        let tanda = TandaTinjau {
            aksi_id: aksi.id,
            oleh: konteks.pengguna_id.clone(),
            waktu: konteks.waktu,
            catatan: CatatanTinjau::baru(catatan)?,
        };
        self.tinjauan.tandai(&tanda).await?;
        let entitas = Some(Entitas::aksi_perangkat(&tanda.aksi_id));
        let entri = EntriLog::baru(konteks, Aksi::AksiPosDitinjau, entitas);
        self.log.catat(&entri).await?;
        Ok(())
    }

    async fn aksi_belum_ditinjau(&self, aksi_id: &str) -> Result<AksiDitolak, GagalTinjauAksi> {
        let aksi = self
            .tinjauan
            .temukan(aksi_id, &CakupanWilayah::Semua)
            .await?;
        let aksi = aksi.ok_or(GagalTinjauAksi::AksiTidakDitemukan)?;
        if aksi.tinjauan.is_some() {
            return Err(GagalTinjauAksi::SudahDitinjau);
        }
        Ok(aksi)
    }
}

#[cfg(test)]
#[path = "tinjauan_tests.rs"]
mod tests;
