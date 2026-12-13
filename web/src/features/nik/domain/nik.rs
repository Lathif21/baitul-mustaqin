use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::santri::domain::JenisKelamin;
use crate::features::wilayah::domain::KodeWilayah;

/// NIK lama bisa 15 digit dengan struktur yang sama (D-81).
const PANJANG_NIK: std::ops::RangeInclusive<usize> = 15..=16;
/// Pada NIK perempuan, tanggal lahir ditambah 40 (NIK-01).
const TAMBAHAN_PUTRI: u8 = 40;

/// Nomor Induk Kependudukan: 16 digit, atau 15 digit pada NIK lama (D-81). Digit 1–6 kode
/// kecamatan, 7–12 tanggal lahir `DDMMYY` (tanggal + 40 untuk perempuan), sisanya nomor urut.
/// Data pribadi: tidak pernah ke URL atau log.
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
#[error("NIK harus 15 atau 16 digit")]
pub struct NikPanjangTidakSah;

impl KodeKesalahan for NikPanjangTidakSah {
    fn kode(&self) -> &'static str {
        "nik_panjang_tidak_sah"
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

/// Tanggal lahir yang diketahui dari data lama, yang bisa tidak lengkap (IMP-06).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LahirDiketahui {
    Tanggal(Tanggal),
    Tahun(i32),
    TidakDiketahui,
}

/// Data pembanding data lama: hanya bagian tanggal lahir yang diketahui yang dicek (D-70).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PembandingSebagian {
    pub lahir: LahirDiketahui,
    pub jenis_kelamin: JenisKelamin,
}

impl From<DataPembanding> for PembandingSebagian {
    fn from(data: DataPembanding) -> Self {
        Self {
            lahir: LahirDiketahui::Tanggal(data.tanggal_lahir),
            jenis_kelamin: data.jenis_kelamin,
        }
    }
}

impl Nik {
    pub fn dari(nilai: &str) -> Result<Self, NikPanjangTidakSah> {
        let nilai = nilai.trim();
        if !PANJANG_NIK.contains(&nilai.len()) || !nilai.bytes().all(|b| b.is_ascii_digit()) {
            return Err(NikPanjangTidakSah);
        }
        let kecamatan = KodeWilayah::dari(&nilai[..6]).map_err(|_| NikPanjangTidakSah)?;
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
        self.bagian_tidak_cocok_sebagian(&PembandingSebagian::from(*data))
    }

    /// Seperti [`Nik::bagian_tidak_cocok`], tetapi bagian tanggal lahir yang tidak diketahui
    /// dilewati (IMP-06).
    pub fn bagian_tidak_cocok_sebagian(&self, data: &PembandingSebagian) -> Vec<BagianTidakCocok> {
        let (hari, jenis_kelamin) = self.hari_dan_jenis_kelamin();
        let mut bagian = Vec::new();
        if !self.is_lahir_cocok(hari, data.lahir) {
            bagian.push(BagianTidakCocok::TanggalLahir);
        }
        if jenis_kelamin != data.jenis_kelamin {
            bagian.push(BagianTidakCocok::JenisKelamin);
        }
        bagian
    }

    fn is_lahir_cocok(&self, hari: u8, lahir: LahirDiketahui) -> bool {
        let yy = |tahun: i32| u8::try_from(tahun.rem_euclid(100)).unwrap_or(u8::MAX);
        match lahir {
            LahirDiketahui::Tanggal(t) => {
                (hari, self.angka(8), self.angka(10)) == (t.hari(), t.bulan(), yy(t.tahun()))
            }
            LahirDiketahui::Tahun(tahun) => self.angka(10) == yy(tahun),
            LahirDiketahui::TidakDiketahui => true,
        }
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
