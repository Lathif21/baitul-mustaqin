//! Langkah scan masuk di pos: periksa (aturan dan pilihan), catat, dan jenis barang baru.

mod catat;
mod jenis_barang;
mod keluar;
mod periksa;

pub use catat::{CatatScanMasuk, HasilCatatMasuk, PermintaanScanMasuk};
pub use jenis_barang::TambahJenisBarang;
pub use keluar::{
    CatatScanKeluar, HasilCatatKeluar, PeriksaScanKeluar, PermintaanScanKeluar, PilihanKeluar,
};
pub use periksa::{PeriksaScanMasuk, PilihanMasuk};

use jiff::Timestamp;

use super::domain::{IzinLokal, KeadaanSantriLokal, PenolakanKeluar, PenolakanMasuk};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

#[derive(Debug, thiserror::Error)]
pub enum GagalKedatangan {
    #[error("{0}")]
    Ditolak(#[from] PenolakanMasuk),
    #[error("{0}")]
    DitolakKeluar(#[from] PenolakanKeluar),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Aturan bersama scan masuk (KED-01) pada waktu scan; bila lolos, izin yang akan dipakai.
fn periksa_aturan(
    keadaan: Option<KeadaanSantriLokal>,
    waktu: Timestamp,
) -> Result<(KeadaanSantriLokal, IzinLokal), PenolakanMasuk> {
    let keadaan = keadaan.ok_or(PenolakanMasuk::DataBelumTersinkron)?;
    aturan::scan_masuk::periksa_scan_masuk(&keadaan.untuk_aturan(), waktu)
        .map_err(PenolakanMasuk::Aturan)?;
    // Lolos aturan berarti ada izin aktif yang berlaku.
    let izin = keadaan
        .izin_aktif
        .clone()
        .ok_or(PenolakanMasuk::DataBelumTersinkron)?;
    Ok((keadaan, izin))
}

#[cfg(test)]
mod keluar_tests;
#[cfg(test)]
mod memori;
#[cfg(test)]
mod tests;
