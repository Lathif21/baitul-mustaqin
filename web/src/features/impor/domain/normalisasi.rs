//! Normalisasi baris data lama yang sudah terbaca (IMP-02, D-67): tanggal lahir dan jenis
//! kelamin. Tanggal masuk sudah dinormalisasi saat kolomnya dikenali (IMP-01).

use crate::bersama::Tanggal;
use crate::features::nik::domain::Nik;
use crate::features::santri::domain::JenisKelamin;

use super::baris_lama::{AlasanGagal, BarisLama};
use super::kabkota::kunci_kabkota;
use super::tanggal_lama::tafsiran_tanggal;

/// Batas 1980 hanya untuk tanggal masuk; santri bisa lahir jauh sebelumnya.
const TAHUN_LAHIR_PALING_AWAL: i32 = 1900;

/// Isian jenis kelamin dirapikan ke huruf besar tanpa tanda baca dan spasi sebelum dicocokkan.
const PUTRA: [&str; 5] = ["L", "LK", "LAKI", "LAKILAKI", "PRIA"];
const PUTRI: [&str; 5] = ["P", "PR", "PEREMPUAN", "WANITA", "W"];

/// Nomor KK juga 16 angka, jadi jenis kelamin hanya dibaca dari nomor berjenis NIK, KTP, atau
/// tanpa jenis.
const JENIS_IDENTITAS_NIK: [&str; 2] = ["NIK", "KTP"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TanggalLahirLama {
    Lengkap(Tanggal),
    /// Hanya tahun yang tertulis; disimpan untuk dilengkapi kemudian.
    HanyaTahun(i32),
    /// Kosong, bukan tanggal kalender, atau di luar 1900 sampai hari ini.
    TidakTerbaca,
}

impl TanggalLahirLama {
    pub fn is_perlu_dilengkapi(self) -> bool {
        !matches!(self, Self::Lengkap(_))
    }
}

/// Baris data lama yang siap dicocokkan dan dibuatkan santri pada langkah berikutnya.
#[derive(Clone, PartialEq, Eq)]
pub struct BarisNormal {
    pub lama: BarisLama,
    pub jenis_kelamin: JenisKelamin,
    pub tanggal_lahir: TanggalLahirLama,
    /// Kunci teks kab/kota untuk pencocokan (IMP-03); kosong bila kolomnya kosong.
    pub kabkota_kunci: Option<String>,
}

pub fn normalkan(lama: BarisLama, hari_ini: Tanggal) -> Result<BarisNormal, AlasanGagal> {
    let jenis_kelamin =
        normalkan_jenis_kelamin(&lama).ok_or(AlasanGagal::JenisKelaminTidakDikenal)?;
    let tanggal_lahir = normalkan_tanggal_lahir(lama.tanggal_lahir.as_deref(), hari_ini);
    let kabkota_kunci = lama.kabkota.as_deref().and_then(kunci_kabkota);
    Ok(BarisNormal {
        lama,
        jenis_kelamin,
        tanggal_lahir,
        kabkota_kunci,
    })
}

pub fn normalkan_tanggal_lahir(teks: Option<&str>, hari_ini: Tanggal) -> TanggalLahirLama {
    let Some(teks) = teks.map(str::trim) else {
        return TanggalLahirLama::TidakTerbaca;
    };
    let is_wajar =
        |tanggal: &Tanggal| tanggal.tahun() >= TAHUN_LAHIR_PALING_AWAL && *tanggal <= hari_ini;
    if let Some(tanggal) = tafsiran_tanggal(teks).into_iter().flatten().find(is_wajar) {
        return TanggalLahirLama::Lengkap(tanggal);
    }
    match teks.parse::<i32>() {
        Ok(tahun)
            if teks.len() == 4 && (TAHUN_LAHIR_PALING_AWAL..=hari_ini.tahun()).contains(&tahun) =>
        {
            TanggalLahirLama::HanyaTahun(tahun)
        }
        _ => TanggalLahirLama::TidakTerbaca,
    }
}

/// Isian jenis kelamin; bila tidak dikenal, penanda tanggal di NIK.
pub fn normalkan_jenis_kelamin(lama: &BarisLama) -> Option<JenisKelamin> {
    let dari_isian = lama
        .jenis_kelamin
        .as_deref()
        .and_then(jenis_kelamin_dari_teks);
    dari_isian.or_else(|| jenis_kelamin_dari_nik(lama))
}

fn jenis_kelamin_dari_teks(teks: &str) -> Option<JenisKelamin> {
    let huruf: String = teks
        .chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(char::to_uppercase)
        .collect();
    if PUTRA.contains(&huruf.as_str()) {
        return Some(JenisKelamin::L);
    }
    PUTRI.contains(&huruf.as_str()).then_some(JenisKelamin::P)
}

fn jenis_kelamin_dari_nik(lama: &BarisLama) -> Option<JenisKelamin> {
    nik_dari_identitas(lama)?.jenis_kelamin()
}

/// Nomor identitas berbentuk NIK, bila jenisnya NIK, KTP, atau kosong.
pub(super) fn nik_dari_identitas(lama: &BarisLama) -> Option<Nik> {
    let is_jenis_nik = lama
        .jenis_identitas
        .as_deref()
        .is_none_or(|jenis| JENIS_IDENTITAS_NIK.contains(&jenis));
    if !is_jenis_nik {
        return None;
    }
    Nik::dari(lama.nomor_identitas.as_deref()?).ok()
}

/// Isi tidak ditampilkan di Debug: berisi nama dan tanggal lahir (PRIV-01).
impl std::fmt::Debug for BarisNormal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BarisNormal(..)")
    }
}

#[cfg(test)]
#[path = "normalisasi_tests.rs"]
mod tests;
