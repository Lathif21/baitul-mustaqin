use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::santri::domain::JenisKelamin;
use crate::features::wilayah::domain::KodeWilayah;

const PANJANG_NIK: usize = 16;
/// Pada NIK perempuan, tanggal lahir ditambah 40 (NIK-01).
const TAMBAHAN_PUTRI: u8 = 40;

/// Nomor Induk Kependudukan: 16 digit. Digit 1–6 kode kecamatan, 7–12 tanggal lahir `DDMMYY`
/// (tanggal + 40 untuk perempuan), 13–16 nomor urut. Data pribadi: tidak pernah ke URL atau log.
#[derive(Clone, PartialEq, Eq)]
pub struct Nik {
    nilai: String,
    kecamatan: KodeWilayah,
}

/// Debug tidak menampilkan isi NIK, agar NIK tidak bocor lewat log atau pesan panik (PRIV-01).
impl std::fmt::Debug for Nik {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Nik(..)")
    }
}

#[derive(Debug, thiserror::Error)]
#[error("NIK harus 16 digit")]
pub struct NikBukanEnamBelasDigit;

impl KodeKesalahan for NikBukanEnamBelasDigit {
    fn kode(&self) -> &'static str {
        "nik_bukan_16_digit"
    }
}

/// Bagian NIK yang tidak cocok dengan data santri; pesan menyebut setiap bagian (NIK-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagianTidakCocok {
    Kecamatan,
    TanggalLahir,
    JenisKelamin,
}

impl KodeKesalahan for BagianTidakCocok {
    fn kode(&self) -> &'static str {
        match self {
            Self::Kecamatan => "nik_kecamatan_tidak_ada",
            Self::TanggalLahir => "nik_tanggal_lahir_tidak_cocok",
            Self::JenisKelamin => "nik_jenis_kelamin_tidak_cocok",
        }
    }
}

/// Data santri yang dibandingkan dengan NIK.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataPembanding {
    pub tanggal_lahir: Tanggal,
    pub jenis_kelamin: JenisKelamin,
}

impl Nik {
    pub fn dari(nilai: &str) -> Result<Self, NikBukanEnamBelasDigit> {
        let nilai = nilai.trim();
        if nilai.len() != PANJANG_NIK || !nilai.bytes().all(|b| b.is_ascii_digit()) {
            return Err(NikBukanEnamBelasDigit);
        }
        let kecamatan = KodeWilayah::dari(&nilai[..6]).map_err(|_| NikBukanEnamBelasDigit)?;
        Ok(Self {
            nilai: nilai.to_owned(),
            kecamatan,
        })
    }

    pub fn nilai(&self) -> &str {
        &self.nilai
    }

    pub fn kode_kecamatan(&self) -> &KodeWilayah {
        &self.kecamatan
    }

    /// Bagian tanggal lahir dan jenis kelamin yang tidak cocok; kecamatan diperiksa use case lewat
    /// data wilayah. Tanggal dibaca menurut penanda di NIK, agar satu kesalahan tidak terhitung
    /// dua kali.
    pub fn bagian_tidak_cocok(&self, data: &DataPembanding) -> Vec<BagianTidakCocok> {
        let (hari, jenis_kelamin) = self.hari_dan_jenis_kelamin();
        let lahir = data.tanggal_lahir;
        let yy = u8::try_from(lahir.tahun().rem_euclid(100)).unwrap_or(u8::MAX);
        let tanggal_cocok =
            (hari, self.angka(8), self.angka(10)) == (lahir.hari(), lahir.bulan(), yy);
        let mut bagian = Vec::new();
        if !tanggal_cocok {
            bagian.push(BagianTidakCocok::TanggalLahir);
        }
        if jenis_kelamin != data.jenis_kelamin {
            bagian.push(BagianTidakCocok::JenisKelamin);
        }
        bagian
    }

    /// Jenis kelamin menurut penanda tanggal di NIK; `None` bila tanggalnya bukan 1–31 atau
    /// 41–71. Dipakai impor data lama bila kolom jenis kelamin tidak terbaca (IMP-02).
    pub fn jenis_kelamin(&self) -> Option<JenisKelamin> {
        let (hari, jenis_kelamin) = self.hari_dan_jenis_kelamin();
        (1..=31).contains(&hari).then_some(jenis_kelamin)
    }

    fn hari_dan_jenis_kelamin(&self) -> (u8, JenisKelamin) {
        let dd = self.angka(6);
        if dd > TAMBAHAN_PUTRI {
            return (dd - TAMBAHAN_PUTRI, JenisKelamin::P);
        }
        (dd, JenisKelamin::L)
    }

    /// Dua digit mulai dari posisi itu; NIK sudah pasti berisi angka saja.
    fn angka(&self, mulai: usize) -> u8 {
        self.nilai[mulai..mulai + 2].parse().unwrap_or(0)
    }
}

/// Status NIK (NIK-04, D-22): verifikasi Dukcapil bisa ditambahkan tanpa mengubah alur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusNik {
    BelumDiisi,
    ValidLokal,
    TerverifikasiDukcapil,
}

impl StatusNik {
    pub const SEMUA: [Self; 3] = [
        Self::BelumDiisi,
        Self::ValidLokal,
        Self::TerverifikasiDukcapil,
    ];

    pub fn kode(self) -> &'static str {
        match self {
            Self::BelumDiisi => "belum_diisi",
            Self::ValidLokal => "valid_lokal",
            Self::TerverifikasiDukcapil => "terverifikasi_dukcapil",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|status| status.kode() == kode)
    }
}

#[cfg(test)]
#[path = "nik_tests.rs"]
mod tests;
