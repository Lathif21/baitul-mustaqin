//! Laporan Penitipan (LAP-03, D-88): status semua loker sekarang, dan riwayat penitipan dalam
//! periode bila periode dipilih.

use std::time::SystemTime;

use crate::features::penitipan::domain::{CaraAmbil, JenisKejadian};
use crate::features::santri::domain::JenisKelamin;

use super::buku::{Buku, Lembar, Sel};
use super::periode::Periode;

/// Santri yang memakai loker lewat penitipan aktif.
#[derive(Clone, PartialEq, Eq)]
pub struct PemakaiLoker {
    pub nomor_santri: Option<String>,
    pub nama: String,
}

/// Satu baris per loker kosong, atau per penitipan aktif bila loker terisi (D-30).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisLoker {
    pub kode: String,
    pub jenis_kelamin: JenisKelamin,
    pub pemakai: Option<PemakaiLoker>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct BarangLaporan {
    pub jenis: String,
    pub jumlah: u32,
    pub keterangan: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct KejadianLaporan {
    pub jenis: JenisKejadian,
    pub keterangan: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct PenitipanLaporan {
    pub nomor_santri: Option<String>,
    pub nama: String,
    pub kode_loker: String,
    pub barang: Vec<BarangLaporan>,
    pub dititipkan_at: SystemTime,
    pub diambil_at: Option<SystemTime>,
    pub cara_ambil: Option<CaraAmbil>,
    pub kejadian: Vec<KejadianLaporan>,
}

/// Isi tidak ditampilkan di Debug: berisi nama dan keterangan bebas (PRIV-01).
impl std::fmt::Debug for PemakaiLoker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PemakaiLoker(..)")
    }
}

impl std::fmt::Debug for PenitipanLaporan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PenitipanLaporan(..)")
    }
}

/// Tanpa periode hanya lembar "Status Loker".
pub fn buku_penitipan(
    periode: Option<Periode>,
    loker: &[BarisLoker],
    penitipan: &[PenitipanLaporan],
) -> Buku {
    let mut lembar = vec![status_loker(loker)];
    if periode.is_some() {
        lembar.push(riwayat_penitipan(penitipan));
    }
    let label = periode.map_or_else(|| "status-loker".to_owned(), Periode::label);
    Buku {
        nama_file: format!("laporan-penitipan-{label}.xlsx"),
        lembar,
    }
}

fn status_loker(loker: &[BarisLoker]) -> Lembar {
    Lembar {
        nama: "Status Loker",
        kolom: vec![
            "Kode loker",
            "Untuk",
            "Status",
            "Nomor santri",
            "Nama pemakai",
        ],
        baris: loker.iter().map(baris_loker).collect(),
    }
}

fn baris_loker(loker: &BarisLoker) -> Vec<Sel> {
    let untuk = match loker.jenis_kelamin {
        JenisKelamin::L => "Putra",
        JenisKelamin::P => "Putri",
    };
    let pemakai = loker.pemakai.as_ref();
    vec![
        Sel::teks(loker.kode.clone()),
        Sel::teks(untuk),
        Sel::teks(if pemakai.is_some() {
            "Terisi"
        } else {
            "Kosong"
        }),
        Sel::teks_atau_kosong(pemakai.and_then(|p| p.nomor_santri.clone())),
        Sel::teks_atau_kosong(pemakai.map(|p| p.nama.clone())),
    ]
}

const KOLOM_RIWAYAT: [&str; 8] = [
    "Nomor santri",
    "Nama",
    "Loker",
    "Barang",
    "Waktu titip",
    "Waktu ambil",
    "Cara ambil",
    "Kejadian",
];

fn riwayat_penitipan(penitipan: &[PenitipanLaporan]) -> Lembar {
    Lembar {
        nama: "Riwayat Penitipan",
        kolom: KOLOM_RIWAYAT.to_vec(),
        baris: penitipan.iter().map(baris_riwayat).collect(),
    }
}

fn baris_riwayat(satu: &PenitipanLaporan) -> Vec<Sel> {
    vec![
        Sel::teks_atau_kosong(satu.nomor_santri.clone()),
        Sel::teks(satu.nama.clone()),
        Sel::teks(satu.kode_loker.clone()),
        Sel::teks(teks_barang(&satu.barang)),
        Sel::Waktu(satu.dititipkan_at),
        Sel::waktu_atau_kosong(satu.diambil_at),
        Sel::teks_atau_kosong(satu.cara_ambil.map(label_cara_ambil)),
        Sel::teks(teks_kejadian(&satu.kejadian)),
    ]
}

/// Misalnya `Ponsel ×1 (hitam); Baju ×3`.
pub fn teks_barang(barang: &[BarangLaporan]) -> String {
    let satu = |barang: &BarangLaporan| match &barang.keterangan {
        Some(keterangan) => format!("{} ×{} ({keterangan})", barang.jenis, barang.jumlah),
        None => format!("{} ×{}", barang.jenis, barang.jumlah),
    };
    barang.iter().map(satu).collect::<Vec<_>>().join("; ")
}

/// Misalnya `Hilang: tertinggal di loker; Rusak: layar retak`.
pub fn teks_kejadian(kejadian: &[KejadianLaporan]) -> String {
    let satu = |kejadian: &KejadianLaporan| {
        format!(
            "{}: {}",
            label_kejadian(kejadian.jenis),
            kejadian.keterangan
        )
    };
    kejadian.iter().map(satu).collect::<Vec<_>>().join("; ")
}

fn label_cara_ambil(cara: CaraAmbil) -> &'static str {
    match cara {
        CaraAmbil::TandaTerima => "Tanda terima",
        CaraAmbil::KartuSantri => "Kartu santri",
    }
}

fn label_kejadian(jenis: JenisKejadian) -> &'static str {
    match jenis {
        JenisKejadian::Hilang => "Hilang",
        JenisKejadian::Rusak => "Rusak",
        JenisKejadian::TidakSesuai => "Tidak sesuai",
    }
}

#[cfg(test)]
#[path = "penitipan_tests.rs"]
mod tests;
