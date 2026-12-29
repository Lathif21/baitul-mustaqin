//! Kab/kota terpilih Laporan Daerah (LAP-02, D-34): minimal satu, dan DPD hanya kab/kotanya
//! sendiri (AUTH-03).

use crate::bersama::KodeKesalahan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::{KodeWilayah, Tingkat};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterDaerah {
    kabkota: Vec<KodeWilayah>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FilterDaerahTidakSah {
    #[error("pilih minimal satu kab/kota")]
    KabkotaKosong,
    #[error("kode bukan kab/kota")]
    BukanKabkota,
    /// Kab/kota di luar wilayah DPD: diperlakukan seperti data yang tidak ada (404).
    #[error("kab/kota di luar cakupan")]
    DiLuarCakupan,
}

impl KodeKesalahan for FilterDaerahTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::KabkotaKosong => "kabkota_wajib",
            Self::BukanKabkota => "bukan_kabkota",
            Self::DiLuarCakupan => "di_luar_cakupan",
        }
    }
}

impl FilterDaerah {
    pub fn baru(
        mut kabkota: Vec<KodeWilayah>,
        cakupan: &CakupanWilayah,
    ) -> Result<Self, FilterDaerahTidakSah> {
        if kabkota.is_empty() {
            return Err(FilterDaerahTidakSah::KabkotaKosong);
        }
        if kabkota
            .iter()
            .any(|kode| kode.tingkat() != Tingkat::Kabkota)
        {
            return Err(FilterDaerahTidakSah::BukanKabkota);
        }
        if !kabkota.iter().all(|kode| cakupan.is_mencakup(kode)) {
            return Err(FilterDaerahTidakSah::DiLuarCakupan);
        }
        kabkota.sort_by(|a, b| a.nilai().cmp(b.nilai()));
        kabkota.dedup();
        Ok(Self { kabkota })
    }

    pub fn kode(&self) -> Vec<&str> {
        self.kabkota.iter().map(KodeWilayah::nilai).collect()
    }

    /// Untuk nama file dan log, misalnya `3507-3573`.
    pub fn label(&self) -> String {
        self.kode().join("-")
    }
}
