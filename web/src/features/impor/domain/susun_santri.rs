//! Menyusun santri dari baris data lama yang sudah diperiksa (IMP-04 s.d. IMP-06, D-70).

use crate::bersama::Tanggal;
use crate::features::nik::domain::Nik;
use crate::features::santri::domain::{DomisiliLama, IdentitasLama, NomorSantri, SantriLamaBaru};
use crate::features::wilayah::domain::KodeWilayah;

use super::baris_lama::{AlasanGagal, BarisLama};
use super::normalisasi::{BarisNormal, TanggalLahirLama};
use super::santri_lama::{AlasanPerluCek, KedatanganLama};

/// Yang ditentukan use case untuk satu baris sebelum santri disusun.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TandaLama {
    pub kode_kabkota: KodeWilayah,
    /// NIK lama yang lolos NIK-01; kosong = "NIK perlu dilengkapi" (IMP-06).
    pub nik: Option<Nik>,
    pub nomor: Option<NomorSantri>,
    pub dpd_pendaftar_id: Option<String>,
    pub kedatangan: KedatanganLama,
    pub hari_ini: Tanggal,
}

/// Hasil menyimpan satu baris, dicatat di `impor_baris` (status dan kode alasan).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HasilSimpan {
    Baru {
        santri_id: String,
    },
    PerluCek {
        santri_id: String,
        alasan: Vec<AlasanPerluCek>,
    },
    Gagal(AlasanGagal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisDisimpan {
    pub baris_id: String,
    pub hasil: HasilSimpan,
}

impl HasilSimpan {
    pub fn tersimpan(santri_id: String, alasan: Vec<AlasanPerluCek>) -> Self {
        if alasan.is_empty() {
            return Self::Baru { santri_id };
        }
        Self::PerluCek { santri_id, alasan }
    }
}

pub fn susun_santri(normal: &BarisNormal, tanda: &TandaLama) -> SantriLamaBaru {
    let lama = &normal.lama;
    SantriLamaBaru {
        nomor: tanda.nomor.clone(),
        nama: lama.nama.clone(),
        jenis_kelamin: normal.jenis_kelamin,
        tempat_lahir: lama.tempat_lahir.clone(),
        tanggal_lahir: tanggal_lahir(normal.tanggal_lahir),
        nik: tanda.nik.clone(),
        nomor_lama: lama.nomor_lama.clone(),
        identitas_lama: identitas_lama(lama, tanda.nik.as_ref()),
        tanggal_masuk_pertama: lama.tanggal_masuk,
        jumlah_kedatangan_sebelumnya: tanda.kedatangan.jumlah,
        perlu_cek_kedatangan: tanda.kedatangan.is_perlu_cek,
        dpd_pendaftar_id: tanda.dpd_pendaftar_id.clone(),
        domisili: DomisiliLama {
            kode_kabkota: tanda.kode_kabkota.clone(),
            berlaku_sejak: lama.tanggal_masuk.unwrap_or(tanda.hari_ini),
        },
    }
}

/// Tanpa NIK, nomor identitas lama disimpan apa adanya sebagai identitas lama (IMP-06).
fn identitas_lama(lama: &BarisLama, nik: Option<&Nik>) -> Option<IdentitasLama> {
    if nik.is_some() {
        return None;
    }
    Some(IdentitasLama {
        jenis: lama.jenis_identitas.clone(),
        nomor: lama.nomor_identitas.clone()?,
    })
}

fn tanggal_lahir(lahir: TanggalLahirLama) -> Option<Tanggal> {
    match lahir {
        TanggalLahirLama::Lengkap(tanggal) => Some(tanggal),
        TanggalLahirLama::HanyaTahun(_) | TanggalLahirLama::TidakTerbaca => None,
    }
}

#[cfg(test)]
#[path = "susun_santri_tests.rs"]
mod tests;
