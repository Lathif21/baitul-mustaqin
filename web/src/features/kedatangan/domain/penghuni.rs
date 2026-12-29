//! Riwayat penghuni kamar (KMR-02, D-87): santri yang kedatangannya aktif di kamar pada satu
//! waktu, atau yang masa tinggalnya beririsan dengan rentang tanggal WIB.

use std::future::Future;
use std::time::{Duration, SystemTime};

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::kedatangan::domain::bulatkan_menit;

/// Rentang tanggal paling panjang, agar hasil tetap satu halaman.
pub const RENTANG_PALING_PANJANG_HARI: i64 = 31;

const SEMENIT: Duration = Duration::from_secs(60);

/// Pilihan Admin di halaman riwayat kamar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PilihanRiwayat {
    /// Waktu tertentu, sampai ke menit.
    PadaWaktu(SystemTime),
    /// Tanggal dari dan sampai, keduanya ikut (inklusif).
    Rentang { dari: Tanggal, sampai: Tanggal },
}

/// Rentang setengah terbuka `[awal, akhir)`. Kedatangan beririsan bila masuk sebelum `akhir` dan
/// belum keluar atau keluar sesudah `awal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RentangWaktu {
    pub awal: SystemTime,
    pub akhir: SystemTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PilihanTidakSah {
    /// Waktu atau tanggal dari layar tidak terbaca.
    #[error("isian waktu tidak terbaca")]
    IsianTidakTerbaca,
    #[error("tanggal sampai sebelum tanggal dari")]
    SampaiSebelumDari,
    #[error("rentang lebih dari {RENTANG_PALING_PANJANG_HARI} hari")]
    TerlaluPanjang,
}

impl KodeKesalahan for PilihanTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::IsianTidakTerbaca => "isian_waktu_tidak_terbaca",
            Self::SampaiSebelumDari => "rentang_terbalik",
            Self::TerlaluPanjang => "rentang_terlalu_panjang",
        }
    }
}

impl PilihanRiwayat {
    /// Waktu tertentu menjadi satu menit penuh, karena waktu kedatangan dibulatkan ke menit.
    pub fn rentang(self) -> Result<RentangWaktu, PilihanTidakSah> {
        match self {
            Self::PadaWaktu(waktu) => {
                let awal = bulatkan_menit(waktu);
                Ok(RentangWaktu {
                    awal,
                    akhir: awal + SEMENIT,
                })
            }
            Self::Rentang { dari, sampai } => rentang_tanggal(dari, sampai),
        }
    }
}

fn rentang_tanggal(dari: Tanggal, sampai: Tanggal) -> Result<RentangWaktu, PilihanTidakSah> {
    let lama_hari = dari.hari_sampai(sampai) + 1;
    if lama_hari < 1 {
        return Err(PilihanTidakSah::SampaiSebelumDari);
    }
    if lama_hari > RENTANG_PALING_PANJANG_HARI {
        return Err(PilihanTidakSah::TerlaluPanjang);
    }
    Ok(RentangWaktu {
        awal: dari.awal_hari_wib(),
        akhir: sampai.besok().awal_hari_wib(),
    })
}

/// Satu kedatangan di kamar, untuk satu baris riwayat.
#[derive(Clone, PartialEq, Eq)]
pub struct PenghuniKamar {
    pub kedatangan_id: String,
    pub santri_id: String,
    pub nomor_santri: Option<String>,
    pub nama: String,
    /// Kab/kota domisili saat scan masuk (D-13).
    pub nama_kabkota: String,
    pub waktu_masuk: SystemTime,
    pub waktu_keluar: Option<SystemTime>,
}

/// Isi tidak ditampilkan di Debug: berisi nama (PRIV-01).
impl std::fmt::Debug for PenghuniKamar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PenghuniKamar(..)")
    }
}

/// Kedatangan di kamar yang beririsan dengan rentang, santri yang dihapus tidak ikut.
pub trait RepositoriPenghuniKamar {
    /// Urut waktu masuk, yang paling awal lebih dulu.
    fn penghuni(
        &self,
        kamar_id: &str,
        rentang: &RentangWaktu,
    ) -> impl Future<Output = Result<Vec<PenghuniKamar>, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "penghuni_tests.rs"]
mod tests;
