//! Status BitLocker drive folder data pos (D-99). Nilai mentah dari Windows dipetakan di sini;
//! pembacaannya ada di balik port agar aturan diuji tanpa Windows.

use std::path::Path;

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusBitLocker {
    Aktif,
    TidakAktif,
    /// Status tidak bisa dibaca (bukan Windows, drive jaringan, PowerShell gagal).
    TidakDiketahui,
}

impl StatusBitLocker {
    /// Memetakan properti Windows `System.Volume.BitLockerProtection`: 1 terlindungi,
    /// 3 sedang mengenkripsi, 6 terkunci; 0 tanpa enkripsi, 2 mati, 4 sedang mendekripsi,
    /// 5 ditangguhkan, 8 menunggu aktivasi.
    pub fn dari_nilai(nilai: Option<u32>) -> Self {
        match nilai {
            Some(1 | 3 | 6) => Self::Aktif,
            Some(0 | 2 | 4 | 5 | 8) => Self::TidakAktif,
            _ => Self::TidakDiketahui,
        }
    }

    /// Peringatan hanya saat drive pasti tidak terenkripsi, agar spanduk tidak muncul palsu.
    pub fn is_perlu_peringatan(self) -> bool {
        self == Self::TidakAktif
    }
}

/// Huruf drive (huruf besar) folder data, misalnya `C` untuk `C:\...` atau `\\?\C:\...`.
pub fn huruf_drive(folder: &Path) -> Option<char> {
    let jalur = folder.to_str()?;
    let jalur = jalur.strip_prefix(r"\\?\").unwrap_or(jalur);
    let mut huruf = jalur.chars();
    let drive = huruf.next().filter(char::is_ascii_alphabetic)?;
    (huruf.next() == Some(':')).then(|| drive.to_ascii_uppercase())
}

/// Membaca nilai `System.Volume.BitLockerProtection` satu drive; `None` bila tidak terbaca.
pub trait PembacaBitLocker {
    fn baca(&self, drive: char) -> Option<u32>;
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
