//! Adaptor sinkron: API pos lewat ureq, database lokal SQLite, dan folder foto.

mod antrean;
mod baris;
pub mod folder;
mod pengaturan;
mod salinan;
pub mod server;
mod tabel;

use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Database lokal untuk semua port penyimpanan sinkron.
pub struct LokalSqlite<'a> {
    pub database: &'a Mutex<Connection>,
}

impl LokalSqlite<'_> {
    fn koneksi(&self) -> Result<MutexGuard<'_, Connection>, GalatPenyimpanan> {
        self.database.lock().map_err(|_| GalatPenyimpanan::Terkunci)
    }
}

#[cfg(test)]
mod tests;
