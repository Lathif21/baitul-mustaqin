//! Bacaan halaman impor: daftar batch dan kemajuan satu batch (IMP-01).

use crate::bersama::GalatPenyimpanan;
use crate::features::impor::domain::{BarisGagal, BarisPerluCek, LaporanImpor, RingkasanBatch};

/// Baris gagal, dan baris perlu cek, yang ditampilkan di halaman kemajuan.
pub const BATAS_BARIS_GAGAL: u32 = 200;

pub struct KemajuanImpor {
    pub batch: RingkasanBatch,
    pub baris_gagal: Vec<BarisGagal>,
    pub baris_perlu_cek: Vec<BarisPerluCek>,
}

pub struct DaftarBatchImpor<L> {
    laporan: L,
}

impl<L: LaporanImpor> DaftarBatchImpor<L> {
    pub fn new(laporan: L) -> Self {
        Self { laporan }
    }

    pub async fn jalankan(&self) -> Result<Vec<RingkasanBatch>, GalatPenyimpanan> {
        self.laporan.daftar().await
    }
}

/// `None` bila batch tidak ada.
pub struct LihatKemajuanImpor<L> {
    laporan: L,
}

impl<L: LaporanImpor> LihatKemajuanImpor<L> {
    pub fn new(laporan: L) -> Self {
        Self { laporan }
    }

    pub async fn jalankan(&self, id: &str) -> Result<Option<KemajuanImpor>, GalatPenyimpanan> {
        let Some(batch) = self.laporan.ringkasan(id).await? else {
            return Ok(None);
        };
        let baris_gagal = self.laporan.baris_gagal(id, BATAS_BARIS_GAGAL).await?;
        let baris_perlu_cek = self.laporan.baris_perlu_cek(id, BATAS_BARIS_GAGAL).await?;
        Ok(Some(KemajuanImpor {
            batch,
            baris_gagal,
            baris_perlu_cek,
        }))
    }
}
