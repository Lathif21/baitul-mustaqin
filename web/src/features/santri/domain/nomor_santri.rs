use crate::bersama::KodeKesalahan;
use crate::features::wilayah::domain::{KodeWilayah, Tingkat};

use super::tanggal_daftar::TanggalDaftar;

/// `NNN` tiga digit: paling banyak 999 santri per tanggal per DPD (D-58).
pub const URUTAN_TERAKHIR: u16 = 999;

const PANJANG_NOMOR: usize = 13;

/// Nomor santri `YYMMDDKKKKNNN` (SAN-02): tanggal pendaftaran, kode DPD (kab/kota), urutan per
/// tanggal per DPD. Hanya dibuat server dan tidak pernah berubah.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NomorSantri(String);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GagalSusunNomor {
    #[error("kode DPD harus kode kab/kota")]
    BukanKabkota,
    #[error("urutan nomor santri untuk tanggal dan DPD ini sudah habis")]
    UrutanHabis,
}

impl KodeKesalahan for GagalSusunNomor {
    fn kode(&self) -> &'static str {
        match self {
            Self::BukanKabkota => "bukan_kabkota",
            Self::UrutanHabis => "urutan_nomor_habis",
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("nomor santri tidak valid")]
pub struct NomorSantriTidakValid;

impl KodeKesalahan for NomorSantriTidakValid {
    fn kode(&self) -> &'static str {
        "nomor_santri_tidak_valid"
    }
}

impl NomorSantri {
    pub fn baru(
        tanggal: &TanggalDaftar,
        kode_dpd: &KodeWilayah,
        urutan: u16,
    ) -> Result<Self, GagalSusunNomor> {
        if kode_dpd.tingkat() != Tingkat::Kabkota {
            return Err(GagalSusunNomor::BukanKabkota);
        }
        if !(1..=URUTAN_TERAKHIR).contains(&urutan) {
            return Err(GagalSusunNomor::UrutanHabis);
        }
        let yy = tanggal.tahun().rem_euclid(100);
        let (mm, dd) = (tanggal.bulan(), tanggal.hari());
        Ok(Self(format!(
            "{yy:02}{mm:02}{dd:02}{}{urutan:03}",
            kode_dpd.nilai()
        )))
    }

    /// Membaca nomor yang sudah ada (database, QR, pencarian). Abad tidak tersimpan di nomor,
    /// jadi 29 Februari diperiksa dengan anggapan tahun 20YY.
    pub fn dari(nilai: &str) -> Result<Self, NomorSantriTidakValid> {
        let is_angka = nilai.len() == PANJANG_NOMOR && nilai.bytes().all(|b| b.is_ascii_digit());
        if !is_angka || !is_bagian_sah(nilai) {
            return Err(NomorSantriTidakValid);
        }
        Ok(Self(nilai.to_owned()))
    }

    pub fn nilai(&self) -> &str {
        &self.0
    }
}

/// `nilai` sudah pasti 13 digit ASCII.
fn is_bagian_sah(nilai: &str) -> bool {
    let angka = |dari: usize, sampai: usize| nilai[dari..sampai].parse::<u16>().unwrap_or(0);
    let tahun = 2000 + i32::from(angka(0, 2));
    let bulan = u8::try_from(angka(2, 4)).unwrap_or(0);
    let hari = u8::try_from(angka(4, 6)).unwrap_or(0);
    let tanggal_sah = TanggalDaftar::dari(tahun, bulan, hari).is_ok();
    let kode_sah = KodeWilayah::dari(&nilai[6..10]).is_ok_and(|k| k.tingkat() == Tingkat::Kabkota);
    tanggal_sah && kode_sah && angka(10, 13) >= 1
}

#[cfg(test)]
#[path = "nomor_santri_tests.rs"]
mod tests;
