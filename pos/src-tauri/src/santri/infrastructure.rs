//! Pencarian di tabel `santri_ringkas`. Nama dicocokkan sebagian tanpa peduli huruf besar/kecil;
//! `%` dan `_` di kata kunci dicari apa adanya.

use std::sync::Mutex;

use rusqlite::{Connection, Params, Row, params};

use super::domain::{KataKunciSantri, RepositoriSantri, RingkasanSantri};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

const CARI_NOMOR: &str = "SELECT id, nomor_santri, nama, jenis_kelamin, tanggal_lahir
     FROM santri_ringkas WHERE nomor_santri = ?1";

const CARI_NAMA: &str = "SELECT id, nomor_santri, nama, jenis_kelamin, tanggal_lahir
     FROM santri_ringkas WHERE tanggal_lahir = ?1 AND lower(nama) LIKE ?2 ESCAPE '\\'
     ORDER BY lower(nama), id LIMIT ?3";

pub struct RepositoriSantriSqlite<'a> {
    pub database: &'a Mutex<Connection>,
}

impl RepositoriSantri for RepositoriSantriSqlite<'_> {
    async fn cari(
        &self,
        kata: &KataKunciSantri,
        batas: usize,
    ) -> Result<Vec<RingkasanSantri>, GalatPenyimpanan> {
        let koneksi = self
            .database
            .lock()
            .map_err(|_| GalatPenyimpanan::Terkunci)?;
        let batas = i64::try_from(batas).unwrap_or(i64::MAX);
        match kata {
            KataKunciSantri::Nomor(nomor) => baca(&koneksi, CARI_NOMOR, params![nomor]),
            KataKunciSantri::NamaTanggalLahir {
                nama,
                tanggal_lahir,
            } => {
                let nilai = params![tanggal_lahir, pola_like(nama), batas];
                baca(&koneksi, CARI_NAMA, nilai)
            }
        }
    }
}

fn baca(
    koneksi: &Connection,
    sql: &str,
    nilai: impl Params,
) -> Result<Vec<RingkasanSantri>, GalatPenyimpanan> {
    let mut perintah = koneksi.prepare(sql)?;
    let baris = perintah.query_map(nilai, ringkasan)?;
    Ok(baris.collect::<Result<_, _>>()?)
}

fn pola_like(nama: &str) -> String {
    let aman = nama
        .to_lowercase()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{aman}%")
}

fn ringkasan(baris: &Row<'_>) -> rusqlite::Result<RingkasanSantri> {
    Ok(RingkasanSantri {
        id: baris.get(0)?,
        nomor_santri: baris.get(1)?,
        nama: baris.get(2)?,
        jenis_kelamin: baris.get(3)?,
        tanggal_lahir: baris.get(4)?,
    })
}

#[cfg(test)]
#[path = "infrastructure_tests.rs"]
mod tests;
