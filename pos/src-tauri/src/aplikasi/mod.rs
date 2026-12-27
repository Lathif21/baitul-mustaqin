//! Keadaan aplikasi yang dipegang Tauri (database lokal) dan status yang ditampilkan di layar.

pub mod commands;

use std::sync::Mutex;

use rusqlite::Connection;
use serde::Serialize;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Satu koneksi database lokal untuk seluruh aplikasi; WAL menjaga pembacaan tetap cepat.
pub struct KeadaanAplikasi {
    pub database: Mutex<Connection>,
}

/// Galat untuk tampilan: `kode` stabil untuk logika, `pesan` berbahasa Indonesia untuk layar.
#[derive(Debug, Serialize)]
pub struct PesanGalat {
    pub kode: &'static str,
    pub pesan: String,
}

impl From<GalatPenyimpanan> for PesanGalat {
    fn from(galat: GalatPenyimpanan) -> Self {
        let kode = match galat {
            GalatPenyimpanan::Sqlite(_) => "database_lokal_gagal",
            GalatPenyimpanan::SkemaLebihBaru(_) => "database_lokal_lebih_baru",
            GalatPenyimpanan::Terkunci => "database_lokal_terkunci",
        };
        let pesan = match galat {
            GalatPenyimpanan::Terkunci => {
                "Database lokal sedang bermasalah. Tutup lalu buka lagi aplikasi.".to_owned()
            }
            GalatPenyimpanan::Sqlite(_) | GalatPenyimpanan::SkemaLebihBaru(_) => {
                format!("Database lokal tidak bisa dipakai: {galat}.")
            }
        };
        Self { kode, pesan }
    }
}
