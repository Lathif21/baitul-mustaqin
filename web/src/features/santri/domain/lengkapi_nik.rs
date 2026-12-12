//! Pelengkapan NIK santri yang belum punya NIK (NIK-03, OP-04, D-74), terutama santri data lama
//! yang "NIK perlu dilengkapi"; izin baru bisa terbit setelah NIK valid (D-21).

use crate::bersama::Tanggal;
use crate::features::nik::domain::{LahirDiketahui, Nik, PembandingSebagian};

use super::{JenisKelamin, Persetujuan};

/// Data santri yang dibutuhkan untuk melengkapi NIK-nya.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SantriUntukNik {
    pub jenis_kelamin: JenisKelamin,
    /// Kosong untuk data lama yang tanggal lahirnya tidak lengkap (D-67).
    pub tanggal_lahir: Option<Tanggal>,
    pub is_ber_nik: bool,
    pub is_ada_persetujuan: bool,
}

impl SantriUntukNik {
    /// Tanggal lahir yang tidak diketahui tidak dicek terhadap NIK (D-74).
    pub fn pembanding(&self) -> PembandingSebagian {
        let lahir = self
            .tanggal_lahir
            .map_or(LahirDiketahui::TidakDiketahui, LahirDiketahui::Tanggal);
        PembandingSebagian {
            lahir,
            jenis_kelamin: self.jenis_kelamin,
        }
    }
}

/// NIK yang lolos NIK-01 dan NIK-02, dengan persetujuan bila santri belum punya (OP-04).
pub struct NikDilengkapi {
    pub santri_id: String,
    pub nik: Nik,
    pub persetujuan: Option<Persetujuan>,
}
