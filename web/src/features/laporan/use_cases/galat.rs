use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::kamar::domain::GagalSimpanKamar;
use crate::features::kedatangan::domain::PilihanTidakSah;

#[derive(Debug, thiserror::Error)]
pub enum GagalEkspor {
    #[error("data laporan tidak ditemukan")]
    TidakDitemukan,
    #[error(transparent)]
    PilihanTidakSah(#[from] PilihanTidakSah),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalEkspor {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "laporan_tidak_ditemukan",
            Self::PilihanTidakSah(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalSimpanKamar> for GagalEkspor {
    fn from(galat: GagalSimpanKamar) -> Self {
        match galat {
            GagalSimpanKamar::TidakDitemukan | GagalSimpanKamar::NomorSudahAda => {
                Self::TidakDitemukan
            }
            GagalSimpanKamar::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}
