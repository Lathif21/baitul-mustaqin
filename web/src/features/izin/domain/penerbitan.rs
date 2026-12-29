//! Syarat penerbitan izin (IZN-01, NIK-03, D-20, D-21). Urutannya mengikuti urutan pengecekan
//! scan masuk (KED-01): di pondok, izin aktif, lalu NIK; terakhir DPD kab/kota domisili.

use crate::bersama::KodeKesalahan;

/// Keadaan santri saat izin diminta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KondisiPenerbitan {
    pub is_di_pondok: bool,
    pub is_ada_izin_aktif: bool,
    /// NIK berstatus `valid_lokal` atau `terverifikasi_dukcapil` (NIK-04).
    pub is_nik_valid: bool,
    /// DPD kab/kota domisili terkini santri; izin dicatat atas DPD ini.
    pub dpd_id: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IzinDitolak {
    #[error("santri sedang di pondok")]
    SantriDiPondok,
    #[error("santri masih punya izin aktif")]
    IzinAktifSudahAda,
    #[error("NIK santri belum valid")]
    NikBelumValid,
    #[error("DPD kab/kota domisili santri belum ada")]
    DpdBelumAda,
}

impl KodeKesalahan for IzinDitolak {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriDiPondok => "santri_di_pondok",
            Self::IzinAktifSudahAda => "izin_aktif_sudah_ada",
            Self::NikBelumValid => "nik_belum_valid",
            Self::DpdBelumAda => "dpd_belum_ada",
        }
    }
}

/// ID DPD tempat izin dicatat bila semua syarat terpenuhi.
pub fn periksa_penerbitan(kondisi: &KondisiPenerbitan) -> Result<String, IzinDitolak> {
    if kondisi.is_di_pondok {
        return Err(IzinDitolak::SantriDiPondok);
    }
    if kondisi.is_ada_izin_aktif {
        return Err(IzinDitolak::IzinAktifSudahAda);
    }
    if !kondisi.is_nik_valid {
        return Err(IzinDitolak::NikBelumValid);
    }
    kondisi.dpd_id.clone().ok_or(IzinDitolak::DpdBelumAda)
}

#[cfg(test)]
#[path = "penerbitan_tests.rs"]
mod tests;
