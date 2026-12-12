//! Santri dari data lama (IMP-04 s.d. IMP-06, D-70): disimpan tanpa persetujuan, foto, dan
//! no. HP; persetujuan dicatat DPD saat melengkapi NIK (OP-04).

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
