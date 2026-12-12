//! Profil santri (SAN-05, D-63) dan daftar santri dengan saringan "belum diisi" (SAN-06) dan
//! "belum lengkap" (D-68).

use crate::bersama::Tanggal;
use crate::features::nik::domain::StatusNik;

use super::kedatangan_sebelumnya::{StatusKedatangan, batas_wajar, status_dari_sebelumnya};
use super::{DomisiliTampil, RingkasanSantri, RiwayatDomisili};

/// Santri per halaman daftar.
pub const UKURAN_HALAMAN_DAFTAR: u32 = 50;

/// Profil santri untuk Admin dan DPD dalam cakupan, dengan semua field D-14.
#[derive(Clone, PartialEq, Eq)]
pub struct ProfilSantri {
    pub santri: RingkasanSantri,
    pub tempat_lahir: Option<String>,
    pub status_nik: StatusNik,
    pub is_ada_foto: bool,
    pub domisili: Option<DomisiliTampil>,
    /// Domisili terbaru lebih dulu (SAN-04).
    pub riwayat_domisili: Vec<RiwayatDomisili>,
    pub data_diri: DataDiriProfil,
    pub kedatangan: KedatanganProfil,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct DataDiriProfil {
    pub nik: Option<String>,
    pub no_hp: Option<String>,
    pub email: Option<String>,
    pub pekerjaan: Option<String>,
}

/// Bagian kedatangan profil. Sampai tabel kedatangan ada (Langkah 5), status dihitung dari jumlah
/// kedatangan sebelumnya saja (D-63).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KedatanganProfil {
    pub tanggal_masuk_pertama: Option<Tanggal>,
    /// Kosong = "belum diisi".
    pub sebelumnya: Option<u32>,
    /// Jumlah dari impor melebihi batas wajar dan belum diperiksa Admin (IMP-05, OP-09).
    pub is_perlu_cek: bool,
}

impl KedatanganProfil {
    pub fn status(&self) -> StatusKedatangan {
        status_dari_sebelumnya(self.sebelumnya)
    }

    pub fn batas_wajar(&self, hari_ini: Tanggal) -> Option<u32> {
        batas_wajar(self.tanggal_masuk_pertama, hari_ini)
    }
}

/// Santri yang ditampilkan daftar santri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaringanDaftar {
    Semua,
    /// Jumlah kedatangan sebelumnya belum diisi (D-63).
    KedatanganBelumDiisi,
    /// Tanpa foto, tanpa NIK, atau kedatangan sebelumnya belum diisi (D-68).
    BelumLengkap,
}

impl SaringanDaftar {
    pub fn kode(self) -> &'static str {
        match self {
            Self::Semua => "semua",
            Self::KedatanganBelumDiisi => "belum_diisi",
            Self::BelumLengkap => "belum_lengkap",
        }
    }
}

/// Halaman daftar santri yang diminta; halaman dimulai dari 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterDaftar {
    pub saringan: SaringanDaftar,
    pub halaman: u32,
}

/// Satu baris daftar santri: ringkasan dan jumlah kedatangan sebelumnya (kosong = belum diisi).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisDaftar {
    pub santri: RingkasanSantri,
    pub sebelumnya: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HalamanDaftar {
    pub santri: Vec<BarisDaftar>,
    pub ada_berikutnya: bool,
}

/// Isi tidak ditampilkan di Debug: berisi nama, NIK, dan kontak (PRIV-01).
impl std::fmt::Debug for ProfilSantri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProfilSantri(..)")
    }
}

impl std::fmt::Debug for DataDiriProfil {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataDiriProfil(..)")
    }
}
