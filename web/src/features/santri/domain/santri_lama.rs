//! Santri dari data lama (IMP-04 s.d. IMP-06, D-70): disimpan tanpa persetujuan, foto, dan
//! no. HP; persetujuan dicatat Admin atau DPD saat melengkapi NIK (D-74).

use crate::bersama::Tanggal;
use crate::features::nik::domain::Nik;
use crate::features::wilayah::domain::KodeWilayah;

use super::{JenisKelamin, NomorSantri};

/// Nomor identitas lama yang tidak dipakai sebagai NIK (IMP-06).
#[derive(Clone, PartialEq, Eq)]
pub struct IdentitasLama {
    pub jenis: Option<String>,
    pub nomor: String,
}

/// Domisili data lama: hanya kab/kota; desa dan alamat dilengkapi kemudian.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomisiliLama {
    pub kode_kabkota: KodeWilayah,
    pub berlaku_sejak: Tanggal,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SantriLamaBaru {
    /// Kosong bila tanggal masuk tidak diketahui (IMP-04).
    pub nomor: Option<NomorSantri>,
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tempat_lahir: Option<String>,
    /// Kosong bila hanya tahun atau tidak terbaca: "perlu dilengkapi" (D-67).
    pub tanggal_lahir: Option<Tanggal>,
    /// Kosong = "NIK perlu dilengkapi" (NIK-03).
    pub nik: Option<Nik>,
    pub nomor_lama: Option<String>,
    pub identitas_lama: Option<IdentitasLama>,
    pub tanggal_masuk_pertama: Option<Tanggal>,
    pub jumlah_kedatangan_sebelumnya: Option<u32>,
    pub perlu_cek_kedatangan: bool,
    pub dpd_pendaftar_id: Option<String>,
    pub domisili: DomisiliLama,
}

/// Isi tidak ditampilkan di Debug: berisi nama, NIK, dan tanggal lahir (PRIV-01).
impl std::fmt::Debug for SantriLamaBaru {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SantriLamaBaru(..)")
    }
}

impl std::fmt::Debug for IdentitasLama {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IdentitasLama(..)")
    }
}

/// "Baris yang sama" pada impor ulang (IMP-07, D-71): nomor lama + nama + tanggal lahir, dengan
/// penulisan dirapikan. Tanggal lahir yang tidak lengkap dicocokkan sebagai kosong.
#[derive(Clone, PartialEq, Eq)]
pub struct KunciSantriLama {
    pub nomor_lama: Option<String>,
    /// Huruf kecil, spasi ganda menjadi satu.
    pub nama: String,
    pub tanggal_lahir: Option<Tanggal>,
}

impl KunciSantriLama {
    pub fn dari(nomor_lama: Option<&str>, nama: &str, tanggal_lahir: Option<Tanggal>) -> Self {
        let nomor_lama = nomor_lama.map(str::trim).filter(|nomor| !nomor.is_empty());
        let nama: Vec<_> = nama.split_whitespace().collect();
        Self {
            nomor_lama: nomor_lama.map(str::to_owned),
            nama: nama.join(" ").to_lowercase(),
            tanggal_lahir,
        }
    }
}

impl std::fmt::Debug for KunciSantriLama {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KunciSantriLama(..)")
    }
}

/// Santri hasil impor sebelumnya yang cocok dengan baris impor ulang.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SantriLamaAda {
    pub id: String,
    /// Kab/kota domisili terkini, untuk nomor santri yang baru bisa dibuat.
    pub kode_kabkota: KodeWilayah,
    pub is_bernomor: bool,
    pub is_ber_nik: bool,
}

#[cfg(test)]
#[path = "santri_lama_tests.rs"]
mod tests;
