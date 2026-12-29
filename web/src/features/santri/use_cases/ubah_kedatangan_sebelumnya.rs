//! Pengisian dan koreksi jumlah kedatangan sebelumnya oleh Admin (SAN-06, D-63).

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::santri::domain::RepositoriKedatanganSebelumnya;

#[derive(Debug, thiserror::Error)]
pub enum GagalUbahKedatangan {
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalUbahKedatangan {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Isian Admin: kosong berarti "belum diisi".
pub struct IsianKedatangan {
    pub santri_id: String,
    pub jumlah: Option<u32>,
}

/// Jumlah kosong berarti "belum diisi". Status kedatangan dihitung dari jumlah ini saat dibaca,
/// jadi langsung ikut berubah. Dijalankan di dalam satu transaksi database bersama lognya.
pub struct UbahKedatanganSebelumnya<K, L> {
    kedatangan: K,
    log: L,
}

impl<K: RepositoriKedatanganSebelumnya, L: PencatatAktivitas> UbahKedatanganSebelumnya<K, L> {
    pub fn new(kedatangan: K, log: L) -> Self {
        Self { kedatangan, log }
    }

    pub async fn jalankan(
        &self,
        isian: &IsianKedatangan,
        konteks: &KonteksAksi,
    ) -> Result<(), GagalUbahKedatangan> {
        let santri_id = &isian.santri_id;
        if !self.kedatangan.simpan(santri_id, isian.jumlah).await? {
            return Err(GagalUbahKedatangan::SantriTidakDitemukan);
        }
        let entitas = Some(Entitas::santri(santri_id));
        let entri = EntriLog::baru(konteks, Aksi::KedatanganSebelumnyaDiubah, entitas);
        Ok(self.log.catat(&entri).await?)
    }
}

#[cfg(test)]
#[path = "ubah_kedatangan_sebelumnya_tests.rs"]
mod tests;
