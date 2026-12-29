use std::time::SystemTime;

use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::nik::domain::{Nik, StatusNik};
use crate::features::wilayah::domain::KodeWilayah;

use super::{Email, JenisKelamin, NoHp, NomorSantri};

/// Isian formulir yang bisa salah; namanya sama dengan nama isian di formulir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BidangSantri {
    Nama,
    JenisKelamin,
    TempatLahir,
    TanggalLahir,
    Nik,
    NoHp,
    Email,
    Desa,
    Rt,
    Rw,
    Foto,
    Persetujuan,
    TanggalPindah,
}

impl BidangSantri {
    pub fn nama_isian(self) -> &'static str {
        match self {
            Self::Nama => "nama",
            Self::JenisKelamin => "jenis_kelamin",
            Self::TempatLahir => "tempat_lahir",
            Self::TanggalLahir => "tanggal_lahir",
            Self::Nik => "nik",
            Self::NoHp => "no_hp",
            Self::Email => "email",
            Self::Desa => "kode_desa",
            Self::Rt => "rt",
            Self::Rw => "rw",
            Self::Foto => "foto",
            Self::Persetujuan => "persetujuan",
            Self::TanggalPindah => "tanggal_pindah",
        }
    }
}

/// Satu isian yang salah beserta kode kesalahannya; handler menerjemahkannya ke pesan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GalatBidang {
    pub bidang: BidangSantri,
    pub kode: &'static str,
}

impl GalatBidang {
    pub const fn kode(bidang: BidangSantri, kode: &'static str) -> Self {
        Self { bidang, kode }
    }

    pub fn baru(bidang: BidangSantri, galat: &impl KodeKesalahan) -> Self {
        Self {
            bidang,
            kode: galat.kode(),
        }
    }
}

pub struct IsianDomisili {
    pub kode_desa: KodeWilayah,
    pub alamat_detail: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
}

/// Isian pendaftaran santri baru apa adanya (SAN-01, D-14). Foto berisi hasil crop di peramban.
pub struct DataSantriBaru {
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tempat_lahir: String,
    pub tanggal_lahir: Tanggal,
    pub nik: String,
    pub no_hp: String,
    pub email: Option<String>,
    pub pekerjaan: Option<String>,
    pub jumlah_kedatangan_sebelumnya: Option<u32>,
    pub domisili: IsianDomisili,
    pub persetujuan: bool,
    pub foto: Vec<u8>,
}

/// Isian yang sudah rapi; teks kosong menjadi `None`.
pub struct IsianSah {
    pub nama: String,
    pub tempat_lahir: String,
    pub kontak: Kontak,
    pub pekerjaan: Option<String>,
    pub alamat: AlamatRapi,
}

pub struct Kontak {
    pub no_hp: NoHp,
    pub email: Option<Email>,
}

pub struct AlamatRapi {
    pub alamat_detail: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
}

/// Isi tidak ditampilkan di Debug: berisi nama, alamat, dan kontak (PRIV-01).
impl std::fmt::Debug for IsianSah {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IsianSah(..)")
    }
}

/// Santri siap disimpan beserta domisili pertamanya.
pub struct SantriBaru {
    pub nomor: NomorSantri,
    pub data: IsianSah,
    pub jenis_kelamin: JenisKelamin,
    pub tanggal_lahir: Tanggal,
    pub nik: Nik,
    pub status_nik: StatusNik,
    pub jumlah_kedatangan_sebelumnya: Option<u32>,
    pub dpd_pendaftar_id: Option<String>,
    pub foto_path: String,
    pub persetujuan: Persetujuan,
    pub domisili: DomisiliBaru,
}

/// Siapa mencatat persetujuan santri atas pengolahan datanya, dan kapan (PRIV-02).
pub struct Persetujuan {
    pub oleh: String,
    pub waktu: SystemTime,
}

pub struct DomisiliBaru {
    pub kode_desa: KodeWilayah,
    pub kode_kabkota: KodeWilayah,
    pub berlaku_sejak: Tanggal,
}
