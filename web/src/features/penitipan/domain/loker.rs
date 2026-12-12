//! Loker putra berkode `PA-`, putri `PI-` (D-77). Loker tidak dihapus karena dipakai riwayat
//! penitipan; Admin hanya menambah loker dengan nomor berikutnya.

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::santri::domain::JenisKelamin;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanLoker {
    pub id: String,
    pub kode: String,
    pub jenis_kelamin: JenisKelamin,
    /// 0 berarti kosong (TTP-05).
    pub penitipan_aktif: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LokerBaru {
    pub kode: String,
    pub jenis_kelamin: JenisKelamin,
}

/// Kode loker sesudah nomor terakhir jenis itu; nomor diisi nol sampai tiga digit (PA-001).
pub fn kode_loker_berikutnya(jenis_kelamin: JenisKelamin, nomor_terakhir: u32) -> LokerBaru {
    let awalan = match jenis_kelamin {
        JenisKelamin::L => "PA",
        JenisKelamin::P => "PI",
    };
    LokerBaru {
        kode: format!("{awalan}-{:03}", nomor_terakhir + 1),
        jenis_kelamin,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GagalTambahLoker {
    /// Admin lain menambah loker jenis yang sama pada saat bersamaan.
    #[error("kode loker sudah dipakai")]
    KodeSudahAda,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalTambahLoker {
    fn kode(&self) -> &'static str {
        match self {
            Self::KodeSudahAda => "kode_loker_sudah_ada",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

pub trait RepositoriLoker {
    fn daftar(&self) -> impl Future<Output = Result<Vec<RingkasanLoker>, GalatPenyimpanan>> + Send;

    /// Nomor loker terbesar jenis itu, 0 bila belum ada.
    fn nomor_terakhir(
        &self,
        jenis_kelamin: JenisKelamin,
    ) -> impl Future<Output = Result<u32, GalatPenyimpanan>> + Send;

    /// ID loker baru.
    fn tambah(
        &self,
        loker: &LokerBaru,
    ) -> impl Future<Output = Result<String, GagalTambahLoker>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    mod ttp_05_kode_loker {
        use super::*;

        #[test]
        fn loker_putra_berikutnya_berawalan_pa() {
            let loker = kode_loker_berikutnya(JenisKelamin::L, 100);

            assert_eq!(loker.kode, "PA-101");
        }

        #[test]
        fn loker_putri_pertama_diisi_nol_tiga_digit() {
            let loker = kode_loker_berikutnya(JenisKelamin::P, 0);

            assert_eq!(loker.kode, "PI-001");
        }

        #[test]
        fn nomor_lebih_dari_tiga_digit_tidak_dipotong() {
            let loker = kode_loker_berikutnya(JenisKelamin::L, 999);

            assert_eq!(loker.kode, "PA-1000");
        }
    }
}
