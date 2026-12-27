//! Pencarian santri offline dari salinan lokal (SAN-03). Kata kunci dibaca seperti di server
//! (D-61) dengan kode galat yang sama, kecuali NIK: salinan lokal tidak menyimpan NIK, jadi
//! pencarian NIK diarahkan ke web.

use std::future::Future;

use serde::Serialize;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Hasil paling banyak sekian santri, sama dengan web (D-61).
pub const BATAS_HASIL_CARI: usize = 50;

/// Nama paling pendek yang dicari, sama dengan web (D-61).
pub const PANJANG_NAMA_MIN: usize = 2;

const PANJANG_NOMOR_SANTRI: usize = 13;

#[derive(Clone, PartialEq, Eq)]
pub enum KataKunciSantri {
    Nomor(String),
    NamaTanggalLahir { nama: String, tanggal_lahir: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum KataKunciTidakSah {
    #[error("kata kunci terlalu pendek")]
    TerlaluPendek,
    #[error("pencarian nama memerlukan tanggal lahir")]
    TanggalLahirWajib,
    #[error("tanggal lahir tidak sah")]
    TanggalLahirTidakSah,
    #[error("NIK hanya bisa dicari di web")]
    NikHanyaDiWeb,
}

impl KataKunciTidakSah {
    pub fn kode(self) -> &'static str {
        match self {
            Self::TerlaluPendek => "kata_kunci_terlalu_pendek",
            Self::TanggalLahirWajib => "tanggal_lahir_wajib_untuk_nama",
            Self::TanggalLahirTidakSah => "tanggal_lahir_tidak_sah",
            Self::NikHanyaDiWeb => "cari_nik_lewat_web",
        }
    }
}

impl KataKunciSantri {
    /// 13 angka = nomor santri, 15 atau 16 angka = NIK (D-81), selain itu nama. Spasi di awal,
    /// di akhir, dan berulang di tengah diabaikan. Tanggal lahir berformat `YYYY-MM-DD`.
    pub fn dari(kata: &str, tanggal_lahir: Option<&str>) -> Result<Self, KataKunciTidakSah> {
        let kata = kata.split_whitespace().collect::<Vec<_>>().join(" ");
        let is_angka = !kata.is_empty() && kata.bytes().all(|b| b.is_ascii_digit());
        match (is_angka, kata.len()) {
            (true, PANJANG_NOMOR_SANTRI) => Ok(Self::Nomor(kata)),
            (true, 15 | 16) => Err(KataKunciTidakSah::NikHanyaDiWeb),
            _ => nama_dengan_tanggal(kata, tanggal_lahir),
        }
    }
}

fn nama_dengan_tanggal(
    nama: String,
    tanggal_lahir: Option<&str>,
) -> Result<KataKunciSantri, KataKunciTidakSah> {
    if nama.chars().count() < PANJANG_NAMA_MIN {
        return Err(KataKunciTidakSah::TerlaluPendek);
    }
    let tanggal_lahir = tanggal_lahir
        .map(str::trim)
        .filter(|tanggal| !tanggal.is_empty())
        .ok_or(KataKunciTidakSah::TanggalLahirWajib)?;
    if !is_format_tanggal(tanggal_lahir) {
        return Err(KataKunciTidakSah::TanggalLahirTidakSah);
    }
    let tanggal_lahir = tanggal_lahir.to_owned();
    Ok(KataKunciSantri::NamaTanggalLahir {
        nama,
        tanggal_lahir,
    })
}

/// `YYYY-MM-DD` dengan angka; tanggal yang tidak ada di kalender cukup tidak menemukan santri.
fn is_format_tanggal(tanggal: &str) -> bool {
    tanggal.len() == 10
        && tanggal.char_indices().all(|(posisi, huruf)| match posisi {
            4 | 7 => huruf == '-',
            _ => huruf.is_ascii_digit(),
        })
}

/// Isi tidak ditampilkan di Debug: berisi nama atau nomor santri (PRIV-01).
impl std::fmt::Debug for KataKunciSantri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let jenis = match self {
            Self::Nomor(_) => "Nomor",
            Self::NamaTanggalLahir { .. } => "NamaTanggalLahir",
        };
        write!(f, "KataKunciSantri::{jenis}(..)")
    }
}

/// Satu baris hasil: cukup untuk mengenali santri sebelum scan masuk.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct RingkasanSantri {
    pub id: String,
    pub nomor_santri: Option<String>,
    pub nama: String,
    pub jenis_kelamin: String,
    pub tanggal_lahir: Option<String>,
    /// Tanda terimanya bisa dicetak ulang (TTP-02).
    pub is_penitipan_aktif: bool,
}

/// Isi tidak ditampilkan di Debug: berisi nama (PRIV-01).
impl std::fmt::Debug for RingkasanSantri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RingkasanSantri(..)")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct HasilCari {
    pub santri: Vec<RingkasanSantri>,
    /// Ada lebih dari [`BATAS_HASIL_CARI`] santri yang cocok.
    pub ada_lainnya: bool,
}

pub trait RepositoriSantri {
    /// Paling banyak `batas` santri yang cocok, urut nama.
    fn cari(
        &self,
        kata: &KataKunciSantri,
        batas: usize,
    ) -> impl Future<Output = Result<Vec<RingkasanSantri>, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
