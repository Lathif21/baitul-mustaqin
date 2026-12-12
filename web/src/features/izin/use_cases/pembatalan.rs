//! Pembatalan izin yang belum dipakai (IZN-02) dan daftar izin (IZN-03).

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::izin::domain::{
    FilterIzin, HalamanIzin, Pembaca, Pembatalan, RepositoriIzin, StatusIzin,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, PencatatAktivitas};

use super::Pelaku;

#[derive(Debug, thiserror::Error)]
pub enum GagalBatalkanIzin {
    #[error("izin tidak ditemukan")]
    IzinTidakDitemukan,
    #[error("izin sudah tidak aktif")]
    IzinTidakAktif,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalBatalkanIzin {
    fn kode(&self) -> &'static str {
        match self {
            Self::IzinTidakDitemukan => "izin_tidak_ditemukan",
            Self::IzinTidakAktif => "izin_tidak_aktif",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Membatalkan izin aktif bersama lognya, di dalam satu transaksi database; mengembalikan ID
/// santrinya. Izin yang sudah dipakai, kedaluwarsa, atau dibatalkan tidak bisa dibatalkan.
pub struct BatalkanIzin<R, L> {
    izin: R,
    log: L,
}

impl<R: RepositoriIzin, L: PencatatAktivitas> BatalkanIzin<R, L> {
    pub fn new(izin: R, log: L) -> Self {
        Self { izin, log }
    }

    pub async fn jalankan(
        &self,
        izin_id: &str,
        pelaku: &Pelaku<'_>,
    ) -> Result<String, GagalBatalkanIzin> {
        let izin = self.izin.temukan(izin_id, pelaku.cakupan).await?;
        let izin = izin.ok_or(GagalBatalkanIzin::IzinTidakDitemukan)?;
        let waktu = pelaku.konteks.waktu;
        if StatusIzin::pada(izin.status, izin.kedaluwarsa_at, waktu) != StatusIzin::Aktif {
            return Err(GagalBatalkanIzin::IzinTidakAktif);
        }
        let pembatalan = Pembatalan {
            izin_id: izin.id.clone(),
            oleh: pelaku.konteks.pengguna_id.clone(),
            waktu,
        };
        self.izin.batalkan(&pembatalan).await?;
        let entitas = Some(Entitas::izin(&izin.id));
        let entri = EntriLog::baru(pelaku.konteks, Aksi::IzinDibatalkan, entitas);
        self.log.catat(&entri).await?;
        Ok(izin.santri_id)
    }
}

/// Izin dalam cakupan pengguna, terbaru lebih dulu, bisa disaring per status (IZN-03).
pub struct DaftarIzin<R> {
    izin: R,
}

impl<R: RepositoriIzin> DaftarIzin<R> {
    pub fn new(izin: R) -> Self {
        Self { izin }
    }

    pub async fn jalankan(
        &self,
        filter: &FilterIzin,
        pembaca: &Pembaca<'_>,
    ) -> Result<HalamanIzin, GalatPenyimpanan> {
        let filter = FilterIzin {
            halaman: filter.halaman.max(1),
            ..*filter
        };
        self.izin.daftar(&filter, pembaca).await
    }
}

#[cfg(test)]
#[path = "pembatalan_tests.rs"]
mod tests;
