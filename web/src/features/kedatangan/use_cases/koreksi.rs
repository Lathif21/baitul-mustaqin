//! Koreksi waktu kedatangan oleh Admin (KED-04, D-85). Hanya Admin yang mengoreksi, jadi
//! kedatangan dicari tanpa batas wilayah.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::kedatangan::domain::{
    AlasanKoreksi, AlasanTidakSah, GagalKoreksi, GagalSimpanKoreksi, KedatanganUntukKoreksi,
    KoreksiBaru, KoreksiTercatat, RepositoriKoreksiKedatangan, WaktuKedatangan,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

/// Isian formulir koreksi.
#[derive(Clone, Debug)]
pub struct IsianKoreksi {
    pub kedatangan_id: String,
    pub waktu: WaktuKedatangan,
    pub alasan: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalKoreksiKedatangan {
    #[error("kedatangan tidak ditemukan")]
    TidakDitemukan,
    #[error(transparent)]
    Waktu(#[from] GagalKoreksi),
    #[error(transparent)]
    Alasan(#[from] AlasanTidakSah),
    #[error("kedatangan tumpang tindih")]
    TumpangTindih,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl From<GagalSimpanKoreksi> for GagalKoreksiKedatangan {
    fn from(galat: GagalSimpanKoreksi) -> Self {
        match galat {
            GagalSimpanKoreksi::TumpangTindih => Self::TumpangTindih,
            GagalSimpanKoreksi::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

impl KodeKesalahan for GagalKoreksiKedatangan {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "kedatangan_tidak_ditemukan",
            Self::Waktu(galat) => galat.kode(),
            Self::Alasan(galat) => galat.kode(),
            Self::TumpangTindih => "kedatangan_tumpang_tindih",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Kedatangan dan koreksinya, untuk halaman koreksi.
pub struct LihatKoreksiKedatangan<R> {
    koreksi: R,
}

impl<R: RepositoriKoreksiKedatangan> LihatKoreksiKedatangan<R> {
    pub fn new(koreksi: R) -> Self {
        Self { koreksi }
    }

    pub async fn jalankan(
        &self,
        kedatangan_id: &str,
    ) -> Result<Option<(KedatanganUntukKoreksi, Vec<KoreksiTercatat>)>, GalatPenyimpanan> {
        let Some(kedatangan) = self.koreksi.temukan(kedatangan_id).await? else {
            return Ok(None);
        };
        let riwayat = self.koreksi.riwayat_koreksi(kedatangan_id).await?;
        Ok(Some((kedatangan, riwayat)))
    }
}

/// Menyimpan koreksi bersama lognya; dijalankan di dalam satu transaksi oleh handler.
pub struct KoreksiKedatangan<R, L> {
    koreksi: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriKoreksiKedatangan, L: PencatatAktivitas> KoreksiKedatangan<R, L> {
    pub fn new(koreksi: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            koreksi,
            log,
            konteks,
        }
    }

    /// Mengembalikan ID santri pemilik kedatangan, untuk kembali ke profilnya.
    pub async fn jalankan(&self, isian: &IsianKoreksi) -> Result<String, GagalKoreksiKedatangan> {
        let kedatangan = self.koreksi.temukan(&isian.kedatangan_id).await?;
        let kedatangan = kedatangan.ok_or(GagalKoreksiKedatangan::TidakDitemukan)?;
        let alasan = AlasanKoreksi::baru(&isian.alasan)?;
        let perubahan = kedatangan.perubahan(&isian.waktu, self.konteks.waktu)?;
        let koreksi = KoreksiBaru {
            kedatangan_id: kedatangan.id,
            santri_id: kedatangan.santri_id,
            perubahan,
            alasan,
            oleh: self.konteks.pengguna_id.clone().unwrap_or_default(),
            waktu: self.konteks.waktu,
        };
        self.koreksi.simpan(&koreksi).await?;
        let entitas = Some(Entitas::kedatangan(&koreksi.kedatangan_id));
        let entri = EntriLog::baru(&self.konteks, Aksi::KedatanganDikoreksi, entitas);
        self.log.catat(&entri).await?;
        Ok(koreksi.santri_id)
    }
}

#[cfg(test)]
#[path = "koreksi_tests.rs"]
mod tests;
