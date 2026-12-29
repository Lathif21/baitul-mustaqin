//! Membuka database lokal dan menjalankan migrasi maju di `pos/src-tauri/migrations/`. Versi
//! skema disimpan di `PRAGMA user_version`; migrasi yang sudah jalan tidak pernah diubah.

use std::path::Path;

use rusqlite::Connection;

/// Urutan migrasi; versi skema = jumlah migrasi yang sudah dijalankan.
const MIGRASI: [&str; 3] = [
    include_str!("../../migrations/0001_buat_tabel_lokal.sql"),
    include_str!("../../migrations/0002_pengaturan_perangkat.sql"),
    include_str!("../../migrations/0003_santri_id_antrean_aksi.sql"),
];

#[derive(Debug, thiserror::Error)]
pub enum GalatPenyimpanan {
    #[error("database lokal gagal: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("database lokal versi {0} lebih baru dari aplikasi ini")]
    SkemaLebihBaru(u32),
    /// Kunci koneksi rusak karena perintah lain panik saat memegangnya.
    #[error("koneksi database lokal terkunci")]
    Terkunci,
}

/// Membuka (atau membuat) database di `path`, lalu menyiapkan skemanya.
pub fn buka(path: &Path) -> Result<Connection, GalatPenyimpanan> {
    siapkan(Connection::open(path)?)
}

/// Mengaktifkan foreign key dan WAL, lalu menjalankan migrasi yang belum jalan.
pub fn siapkan(mut koneksi: Connection) -> Result<Connection, GalatPenyimpanan> {
    koneksi.pragma_update(None, "foreign_keys", true)?;
    koneksi.pragma_update(None, "journal_mode", "WAL")?;
    jalankan_migrasi(&mut koneksi)?;
    Ok(koneksi)
}

pub fn versi_skema(koneksi: &Connection) -> Result<u32, GalatPenyimpanan> {
    Ok(koneksi.pragma_query_value(None, "user_version", |baris| baris.get(0))?)
}

fn jalankan_migrasi(koneksi: &mut Connection) -> Result<(), GalatPenyimpanan> {
    let sudah = versi_skema(koneksi)?;
    let mut versi = 0_u32;
    for sql in MIGRASI {
        versi += 1;
        if versi > sudah {
            let transaksi = koneksi.transaction()?;
            transaksi.execute_batch(sql)?;
            transaksi.pragma_update(None, "user_version", versi)?;
            transaksi.commit()?;
        }
    }
    if sudah > versi {
        return Err(GalatPenyimpanan::SkemaLebihBaru(sudah));
    }
    Ok(())
}

#[cfg(test)]
#[path = "infrastructure_tests.rs"]
mod tests;
