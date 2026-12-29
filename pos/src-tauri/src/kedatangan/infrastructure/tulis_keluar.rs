//! Penulisan scan keluar: kedatangan lokal selesai (penitipan dan barangnya ikut terhapus lewat
//! ON DELETE CASCADE), keluar terakhir santri diperbarui untuk aturan jeda, lalu aksi
//! `scan_keluar` diantrekan, semuanya dalam satu transaksi (rust.md, Local database).

use rusqlite::{Connection, params};
use serde_json::json;

use super::tulis::{Aksi, antrekan};
use crate::kedatangan::domain::RekamanScanKeluar;
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

pub fn scan_keluar(
    koneksi: &mut Connection,
    r: &RekamanScanKeluar,
) -> Result<(), GalatPenyimpanan> {
    let tx = koneksi.transaction()?;
    tx.execute(
        "DELETE FROM kedatangan_aktif WHERE id = ?1",
        [&r.kedatangan_id],
    )?;
    tx.execute(
        "UPDATE santri_ringkas SET keluar_terakhir_at = ?2 WHERE id = ?1",
        params![r.santri_id, r.waktu_keluar.to_string()],
    )?;
    antrekan(&tx, &aksi_scan_keluar(r))?;
    Ok(tx.commit()?)
}

/// Isi mengikuti `fixtures/aksi/scan_keluar.json`; santri hanya dicatat di kolom antrean lokal.
fn aksi_scan_keluar(r: &RekamanScanKeluar) -> Aksi<'_> {
    let pengambilan = r
        .keluar
        .pengambilan
        .as_ref()
        .map(|p| json!({ "penitipan_id": p.penitipan_id, "cara_ambil": p.cara.kode() }));
    Aksi {
        id: &r.aksi_id,
        jenis: "scan_keluar",
        terjadi_at: r.terjadi_at.to_string(),
        pengguna_id: &r.pengguna_id,
        santri_id: Some(&r.santri_id),
        isi: json!({ "kedatangan_id": r.kedatangan_id,
                     "alasan_keluar_awal": r.keluar.alasan_keluar_awal,
                     "pengambilan": pengambilan }),
    }
}
