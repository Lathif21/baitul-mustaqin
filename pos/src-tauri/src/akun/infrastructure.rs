//! Adaptor login pos: `POST /api/pos/masuk`, tabel `sesi_lokal`, dan hash argon2id.

use std::sync::Mutex;

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::json;

use super::domain::{
    AdminServer, Password, PembuatHash, PenolakanServer, RepositoriSesiLokal, ServerMasuk,
    SesiLokal,
};
use crate::jaringan::{GalatServer, KlienServer};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

pub struct ServerMasukUreq<'a> {
    pub klien: &'a KlienServer,
}

impl ServerMasuk for ServerMasukUreq<'_> {
    async fn masuk(
        &self,
        username: &str,
        password: &Password,
    ) -> Result<AdminServer, PenolakanServer> {
        let isi = json!({ "username": username, "password": password.0 });
        let jawaban = self.klien.post_json("/masuk", &isi).map_err(penolakan)?;
        let teks = |nama: &str| jawaban[nama].as_str().map(str::to_owned);
        match (teks("pengguna_id"), teks("nama_tampilan")) {
            (Some(pengguna_id), Some(nama_tampilan)) => Ok(AdminServer {
                pengguna_id,
                nama_tampilan,
            }),
            _ => Err(PenolakanServer::Lain("jawaban_tidak_terbaca".to_owned())),
        }
    }
}

fn penolakan(galat: GalatServer) -> PenolakanServer {
    match galat {
        GalatServer::TidakTerjangkau => PenolakanServer::TidakTerjangkau,
        GalatServer::Ditolak { kode, .. } if kode == "kredensial_salah" => {
            PenolakanServer::KredensialSalah
        }
        GalatServer::Ditolak { kode, .. } if kode == "akun_terkunci" => PenolakanServer::Terkunci,
        GalatServer::Ditolak { kode, .. } => PenolakanServer::Lain(kode),
        GalatServer::TokenTidakSah => PenolakanServer::Lain("token_tidak_sah".to_owned()),
        GalatServer::IsiTidakTerbaca => PenolakanServer::Lain("jawaban_tidak_terbaca".to_owned()),
    }
}

const BACA_SESI: &str = "SELECT pengguna_id, username, nama_tampilan, hash_verifikasi,
            berlaku_sampai, gagal, terkunci_sampai
     FROM sesi_lokal WHERE username = ?1";

/// Satu akun satu baris; username unik, jadi akun lama dengan username sama diganti.
const SIMPAN_SESI: &str = "INSERT INTO sesi_lokal (pengguna_id, username, nama_tampilan,
            hash_verifikasi, berlaku_sampai, gagal, terkunci_sampai)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
     ON CONFLICT (pengguna_id) DO UPDATE SET username = excluded.username,
         nama_tampilan = excluded.nama_tampilan, hash_verifikasi = excluded.hash_verifikasi,
         berlaku_sampai = excluded.berlaku_sampai, gagal = excluded.gagal,
         terkunci_sampai = excluded.terkunci_sampai";

const HAPUS_USERNAME_LAIN: &str =
    "DELETE FROM sesi_lokal WHERE username = ?1 AND pengguna_id <> ?2";

/// Dibandingkan sebagai waktu, bukan teks, agar pecahan detik tidak mengacaukan urutan.
const HAPUS_KEDALUWARSA: &str =
    "DELETE FROM sesi_lokal WHERE julianday(berlaku_sampai) <= julianday(?1)";

pub struct RepositoriSesiLokalSqlite<'a> {
    pub database: &'a Mutex<Connection>,
}

impl RepositoriSesiLokal for RepositoriSesiLokalSqlite<'_> {
    async fn baca(&self, username: &str) -> Result<Option<SesiLokal>, GalatPenyimpanan> {
        let koneksi = self
            .database
            .lock()
            .map_err(|_| GalatPenyimpanan::Terkunci)?;
        let sesi = koneksi
            .query_row(BACA_SESI, params![username], baca_baris)
            .optional()?;
        Ok(sesi)
    }

    async fn simpan(&self, sesi: &SesiLokal) -> Result<(), GalatPenyimpanan> {
        let koneksi = self
            .database
            .lock()
            .map_err(|_| GalatPenyimpanan::Terkunci)?;
        let lama = params![sesi.username, sesi.pengguna_id];
        koneksi.execute(HAPUS_USERNAME_LAIN, lama)?;
        tulis_sesi(&koneksi, sesi)
    }

    async fn hapus_kedaluwarsa(&self, sekarang: Timestamp) -> Result<(), GalatPenyimpanan> {
        let koneksi = self
            .database
            .lock()
            .map_err(|_| GalatPenyimpanan::Terkunci)?;
        koneksi.execute(HAPUS_KEDALUWARSA, params![sekarang.to_string()])?;
        Ok(())
    }
}

fn tulis_sesi(koneksi: &Connection, sesi: &SesiLokal) -> Result<(), GalatPenyimpanan> {
    let berlaku = sesi.berlaku_sampai.to_string();
    let terkunci = sesi.terkunci_sampai.map(|waktu| waktu.to_string());
    let nilai = params![
        sesi.pengguna_id,
        sesi.username,
        sesi.nama_tampilan,
        sesi.hash,
        berlaku,
        sesi.gagal,
        terkunci
    ];
    koneksi.execute(SIMPAN_SESI, nilai)?;
    Ok(())
}

fn baca_baris(baris: &Row<'_>) -> rusqlite::Result<SesiLokal> {
    let terkunci: Option<String> = baris.get(6)?;
    Ok(SesiLokal {
        pengguna_id: baris.get(0)?,
        username: baris.get(1)?,
        nama_tampilan: baris.get(2)?,
        hash: baris.get(3)?,
        berlaku_sampai: waktu(&baris.get::<_, String>(4)?, 4)?,
        gagal: baris.get(5)?,
        terkunci_sampai: terkunci.map(|teks| waktu(&teks, 6)).transpose()?,
    })
}

fn waktu(teks: &str, kolom: usize) -> rusqlite::Result<Timestamp> {
    teks.parse().map_err(|galat: jiff::Error| {
        rusqlite::Error::FromSqlConversionFailure(kolom, rusqlite::types::Type::Text, galat.into())
    })
}

/// Argon2id dengan parameter bawaan dan salt acak per hash.
pub struct HashArgon2;

impl PembuatHash for HashArgon2 {
    fn buat(&self, password: &Password) -> Option<String> {
        let hash = Argon2::default()
            .hash_password(password.0.as_bytes())
            .ok()?;
        Some(hash.to_string())
    }

    fn cocok(&self, password: &Password, hash: &str) -> bool {
        let Ok(hash) = PasswordHash::new(hash) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.0.as_bytes(), &hash)
            .is_ok()
    }
}

#[cfg(test)]
#[path = "infrastructure_tests.rs"]
mod tests;
