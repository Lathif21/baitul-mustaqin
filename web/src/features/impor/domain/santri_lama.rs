//! Santri dari baris data lama (IMP-04 s.d. IMP-06, D-70): NIK lama, jumlah kedatangan
//! sebelumnya, alasan perlu cek, dan urutan pemberian nomor santri.

use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::nik::domain::{LahirDiketahui, Nik, PembandingSebagian};
use crate::features::santri::domain::batas_wajar;
use crate::features::wilayah::domain::KodeWilayah;

use super::baris_lama::BarisLama;
use super::normalisasi::{BarisNormal, TanggalLahirLama, nik_dari_identitas};

/// Baris terbaca yang siap dibuatkan santri, dengan kab/kota hasil pencocokan (IMP-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisSiap {
    pub id: String,
    pub normal: BarisNormal,
    /// Kosong bila teks kab/kota di file kosong.
    pub kode_kabkota: Option<KodeWilayah>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlasanPerluCek {
    /// Tanggal masuk atau kab/kota kosong, jadi nomor santri belum bisa dibuat (IMP-04).
    TanpaNomor,
    /// Jumlah kedatangan melebihi batas wajar OP-09 (IMP-05).
    KedatanganDiAtasBatas,
    /// NIK lama tidak lolos NIK-01 atau sudah dipakai santri lain (IMP-06).
    NikPerluDilengkapi,
}

impl KodeKesalahan for AlasanPerluCek {
    fn kode(&self) -> &'static str {
        match self {
            Self::TanpaNomor => "tanpa_nomor_santri",
            Self::KedatanganDiAtasBatas => "kedatangan_di_atas_batas",
            Self::NikPerluDilengkapi => "nik_perlu_dilengkapi",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KedatanganLama {
    /// Kosong = "belum diisi" (D-37).
    pub jumlah: Option<u32>,
    pub is_perlu_cek: bool,
}

/// NIK lama yang cocok dengan jenis kelamin dan bagian tanggal lahir yang diketahui (IMP-06).
/// Kecamatan dan keunikan diperiksa use case lewat data wilayah dan data santri.
pub fn calon_nik(normal: &BarisNormal) -> Option<Nik> {
    let nik = nik_dari_identitas(&normal.lama)?;
    let pembanding = PembandingSebagian {
        lahir: lahir_diketahui(normal.tanggal_lahir),
        jenis_kelamin: normal.jenis_kelamin,
    };
    nik.bagian_tidak_cocok_sebagian(&pembanding)
        .is_empty()
        .then_some(nik)
}

fn lahir_diketahui(lahir: TanggalLahirLama) -> LahirDiketahui {
    match lahir {
        TanggalLahirLama::Lengkap(tanggal) => LahirDiketahui::Tanggal(tanggal),
        TanggalLahirLama::HanyaTahun(tahun) => LahirDiketahui::Tahun(tahun),
        TanggalLahirLama::TidakTerbaca => LahirDiketahui::TidakDiketahui,
    }
}

/// Jumlah kedatangan dari kolom data lama, ditandai bila di atas batas OP-09 (IMP-05).
pub fn kedatangan_lama(normal: &BarisNormal, hari_ini: Tanggal) -> KedatanganLama {
    let jumlah = normal.lama.jumlah_kedatangan;
    let batas = batas_wajar(normal.lama.tanggal_masuk, hari_ini);
    let is_perlu_cek = matches!((jumlah, batas), (Some(jumlah), Some(batas)) if jumlah > batas);
    KedatanganLama {
        jumlah,
        is_perlu_cek,
    }
}

/// Semua alasan baris perlu dicek Admin, urut seperti di [`AlasanPerluCek`].
pub fn alasan_perlu_cek(
    is_bernomor: bool,
    kedatangan: KedatanganLama,
    is_nik_ada: bool,
) -> Vec<AlasanPerluCek> {
    [
        (!is_bernomor).then_some(AlasanPerluCek::TanpaNomor),
        kedatangan
            .is_perlu_cek
            .then_some(AlasanPerluCek::KedatanganDiAtasBatas),
        (!is_nik_ada).then_some(AlasanPerluCek::NikPerluDilengkapi),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Urutan nomor per tanggal per DPD mengikuti nomor lama, lalu nama (IMP-04).
pub fn urutkan_untuk_nomor(baris: &mut [BarisSiap]) {
    baris.sort_by(|a, b| kunci_urut(a).cmp(&kunci_urut(b)));
}

/// Nomor lama berupa angka dibandingkan sebagai angka ("9" sebelum "10"); baris tanpa nomor lama
/// paling akhir.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum NomorLamaUrut<'a> {
    Angka(u64),
    Teks(&'a str),
    Kosong,
}

fn kunci_urut(baris: &BarisSiap) -> (Option<Tanggal>, Option<&str>, NomorLamaUrut<'_>, &str) {
    let lama: &BarisLama = &baris.normal.lama;
    let nomor_lama = match lama.nomor_lama.as_deref().map(str::trim) {
        None => NomorLamaUrut::Kosong,
        Some(teks) => teks
            .parse()
            .map_or(NomorLamaUrut::Teks(teks), NomorLamaUrut::Angka),
    };
    let kabkota = baris.kode_kabkota.as_ref().map(KodeWilayah::nilai);
    (lama.tanggal_masuk, kabkota, nomor_lama, &lama.nama)
}

#[cfg(test)]
#[path = "santri_lama_tests.rs"]
mod tests;
