//! Isi file laporan tanpa format file: lembar, judul kolom, dan sel. Penulis `.xlsx` ada di
//! infrastruktur, sehingga isi laporan bisa dites tanpa membaca file Excel.

use std::time::SystemTime;

use crate::bersama::Tanggal;

#[derive(Clone, PartialEq, Eq)]
pub enum Sel {
    Teks(String),
    Angka(u64),
    /// Ditulis dalam WIB, `DD-MM-YYYY HH:mm`.
    Waktu(SystemTime),
    /// Ditulis `DD-MM-YYYY`.
    Tanggal(Tanggal),
    Kosong,
}

impl Sel {
    pub fn teks(isi: impl Into<String>) -> Self {
        Self::Teks(isi.into())
    }

    pub fn teks_atau_kosong(isi: Option<impl Into<String>>) -> Self {
        isi.map_or(Self::Kosong, Self::teks)
    }

    pub fn waktu_atau_kosong(waktu: Option<SystemTime>) -> Self {
        waktu.map_or(Self::Kosong, Self::Waktu)
    }
}

/// Isi sel tidak ditampilkan di Debug: bisa berisi nama atau alamat (PRIV-01).
impl std::fmt::Debug for Sel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sel(..)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lembar {
    pub nama: &'static str,
    pub kolom: Vec<&'static str>,
    pub baris: Vec<Vec<Sel>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buku {
    /// Tanpa data pribadi, misalnya `laporan-pusat-2026-12-01..2026-12-31.xlsx`.
    pub nama_file: String,
    pub lembar: Vec<Lembar>,
}
