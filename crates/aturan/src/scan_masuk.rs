//! Urutan pengecekan scan masuk (KED-01): masih di pondok, izin aktif, jeda, lalu NIK valid.
//! Pengecekan pertama yang gagal menentukan penolakan.

use std::fmt;

use jiff::Timestamp;
use jiff::civil::Date;

use crate::jeda::periksa_jeda;

/// Keadaan santri saat dipindai, disiapkan pemanggil dari datanya sendiri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeadaanSantri {
    /// Ada kedatangan aktif (D-07).
    pub is_di_pondok: bool,
    /// Kedaluwarsa izin berstatus aktif, bila ada (D-18).
    pub izin_aktif_kedaluwarsa_at: Option<Timestamp>,
    pub keluar_terakhir: Option<Timestamp>,
    pub is_nik_valid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenolakanScanMasuk {
    MasihDiPondok,
    TanpaIzin,
    JedaBelumTerpenuhi { boleh_masuk: Date },
    NikBelumValid,
}

impl PenolakanScanMasuk {
    pub fn kode(&self) -> &'static str {
        match self {
            Self::MasihDiPondok => "masih_di_pondok",
            Self::TanpaIzin => "tanpa_izin",
            Self::JedaBelumTerpenuhi { .. } => "jeda_belum_terpenuhi",
            Self::NikBelumValid => "nik_belum_valid",
        }
    }
}

impl fmt::Display for PenolakanScanMasuk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kode())
    }
}

impl std::error::Error for PenolakanScanMasuk {}

pub fn periksa_scan_masuk(
    santri: &KeadaanSantri,
    waktu_scan: Timestamp,
) -> Result<(), PenolakanScanMasuk> {
    if santri.is_di_pondok {
        return Err(PenolakanScanMasuk::MasihDiPondok);
    }
    if !is_izin_berlaku(santri.izin_aktif_kedaluwarsa_at, waktu_scan) {
        return Err(PenolakanScanMasuk::TanpaIzin);
    }
    periksa_jeda(santri.keluar_terakhir, waktu_scan).map_err(|belum| {
        PenolakanScanMasuk::JedaBelumTerpenuhi {
            boleh_masuk: belum.boleh_masuk,
        }
    })?;
    if !santri.is_nik_valid {
        return Err(PenolakanScanMasuk::NikBelumValid);
    }
    Ok(())
}

/// Izin berlaku sebelum waktu kedaluwarsanya; tepat pada waktu itu sudah tidak berlaku.
fn is_izin_berlaku(kedaluwarsa_at: Option<Timestamp>, waktu_scan: Timestamp) -> bool {
    kedaluwarsa_at.is_some_and(|kedaluwarsa| waktu_scan < kedaluwarsa)
}
