//! Kejadian penitipan yang dicatat Admin di web (TTP-04, D-85). Hanya Admin yang mencatat, jadi
//! penitipan dicari tanpa batas wilayah.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::penitipan::domain::{
    JenisKejadian, KejadianBaru, KejadianTercatat, KeteranganKejadian, KeteranganTidakSah,
    PenitipanUntukKejadian, RepositoriKejadianPenitipan,
};

#[derive(Clone, Debug)]
pub struct IsianKejadian {
    pub penitipan_id: String,
    pub jenis: JenisKejadian,
    pub keterangan: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalCatatKejadian {
    #[error("penitipan tidak ditemukan")]
    TidakDitemukan,
    #[error(transparent)]
    Keterangan(#[from] KeteranganTidakSah),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalCatatKejadian {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "penitipan_tidak_ditemukan",
            Self::Keterangan(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Penitipan dan kejadiannya, untuk halaman kejadian.
pub struct LihatKejadianPenitipan<R> {
    kejadian: R,
}

impl<R: RepositoriKejadianPenitipan> LihatKejadianPenitipan<R> {
    pub fn new(kejadian: R) -> Self {
        Self { kejadian }
    }

    pub async fn jalankan(
        &self,
        penitipan_id: &str,
    ) -> Result<Option<(PenitipanUntukKejadian, Vec<KejadianTercatat>)>, GalatPenyimpanan> {
        let Some(penitipan) = self.kejadian.temukan(penitipan_id).await? else {
            return Ok(None);
        };
        let semua = self.kejadian.kejadian(penitipan_id).await?;
        Ok(Some((penitipan, semua)))
    }
}

/// Menyimpan kejadian bersama lognya; dijalankan di dalam satu transaksi oleh handler.
pub struct CatatKejadianPenitipan<R, L> {
    kejadian: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriKejadianPenitipan, L: PencatatAktivitas> CatatKejadianPenitipan<R, L> {
    pub fn new(kejadian: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            kejadian,
            log,
            konteks,
        }
    }

    pub async fn jalankan(&self, isian: &IsianKejadian) -> Result<(), GagalCatatKejadian> {
        let penitipan = self.kejadian.temukan(&isian.penitipan_id).await?;
        let penitipan = penitipan.ok_or(GagalCatatKejadian::TidakDitemukan)?;
        let kejadian = KejadianBaru {
            penitipan_id: penitipan.id,
            jenis: isian.jenis,
            keterangan: KeteranganKejadian::baru(&isian.keterangan)?,
            oleh: self.konteks.pengguna_id.clone().unwrap_or_default(),
            waktu: self.konteks.waktu,
        };
        self.kejadian.simpan(&kejadian).await?;
        let entitas = Some(Entitas::penitipan(&kejadian.penitipan_id));
        let entri = EntriLog::baru(&self.konteks, Aksi::KejadianPenitipanDicatat, entitas);
        self.log.catat(&entri).await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "kejadian_tests.rs"]
mod tests;
