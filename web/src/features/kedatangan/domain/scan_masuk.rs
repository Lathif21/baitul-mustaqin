//! Scan masuk dari pos (KED-01, D-78): kedatangan beserta penitipannya, diterima atau ditolak
//! bersama. Server memeriksa lagi dengan datanya sendiri pada waktu kejadian di perangkat.

use std::time::SystemTime;

use aturan::scan_masuk::PenolakanScanMasuk;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::penitipan::domain::PenitipanBaru;
use crate::features::santri::domain::JenisKelamin;

/// Isi aksi `scan_masuk`; ID kedatangan dibuat perangkat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanMasukBaru {
    pub kedatangan_id: String,
    pub santri_id: String,
    pub izin_id: String,
    pub kamar_id: String,
    pub penitipan: Option<PenitipanBaru>,
}

/// Keadaan santri di server saat aksi diproses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeadaanMasuk {
    pub jenis_kelamin: JenisKelamin,
    pub is_di_pondok: bool,
    pub izin_aktif: Option<IzinAktif>,
    pub keluar_terakhir: Option<SystemTime>,
    pub is_nik_valid: bool,
    /// Domisili terkini; dicatat di kedatangan (D-13).
    pub domisili_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IzinAktif {
    pub id: String,
    pub kedaluwarsa_at: SystemTime,
}

/// Kedatangan yang siap disimpan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KedatanganMasuk {
    pub id: String,
    pub santri_id: String,
    pub izin_id: String,
    pub kamar_id: String,
    pub domisili_id: String,
    pub waktu_masuk: SystemTime,
    pub dicatat_oleh: String,
    pub perangkat_id: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalScanMasuk {
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    /// Masih di pondok, tanpa izin, jeda belum terpenuhi, atau NIK belum valid (aturan bersama).
    #[error(transparent)]
    Aturan(#[from] PenolakanScanMasuk),
    #[error("izin bukan izin aktif santri ini")]
    IzinTidakSesuai,
    #[error("kamar tidak ada atau bukan untuk jenis kelamin santri")]
    KamarTidakSesuai,
    #[error("loker tidak ada atau bukan untuk jenis kelamin santri")]
    LokerTidakSesuai,
    #[error("jenis barang tidak ditemukan")]
    JenisBarangTidakDitemukan,
    #[error("kode tanda terima sudah dipakai")]
    KodeTandaTerimaDipakai,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalScanMasuk {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::Aturan(penolakan) => penolakan.kode(),
            Self::IzinTidakSesuai => "izin_tidak_sesuai",
            Self::KamarTidakSesuai => "kamar_tidak_sesuai",
            Self::LokerTidakSesuai => "loker_tidak_sesuai",
            Self::JenisBarangTidakDitemukan => "jenis_barang_tidak_ditemukan",
            Self::KodeTandaTerimaDipakai => "kode_tanda_terima_dipakai",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}
