//! Penulisan scan masuk: tabel lokal dan `antrean_aksi` dalam satu transaksi (rust.md, Local
//! database). Isi aksi mengikuti `fixtures/aksi/scan_masuk.json` dan `umum.json` (D-78, D-79).

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};

use crate::kedatangan::domain::{RekamanJenisBarangBaru, RekamanPenitipan, RekamanScanMasuk};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Satu baris `antrean_aksi`.
pub(super) struct Aksi<'a> {
    pub id: &'a str,
    pub jenis: &'a str,
    pub terjadi_at: String,
    pub pengguna_id: &'a str,
    /// Hanya di perangkat: santri yang ditarik ulang bila aksi ditolak.
    pub santri_id: Option<&'a str>,
    pub isi: Value,
}

pub fn scan_masuk(koneksi: &mut Connection, r: &RekamanScanMasuk) -> Result<(), GalatPenyimpanan> {
    let tx = koneksi.transaction()?;
    tulis_kedatangan(&tx, r)?;
    if let Some(penitipan) = &r.penitipan {
        tulis_penitipan(&tx, r, penitipan)?;
    }
    antrekan(&tx, &aksi_scan_masuk(r))?;
    Ok(tx.commit()?)
}

pub fn jenis_barang_baru(
    koneksi: &mut Connection,
    r: &RekamanJenisBarangBaru,
) -> Result<(), GalatPenyimpanan> {
    let tx = koneksi.transaction()?;
    let (id, nama) = (&r.jenis.id, &r.jenis.nama);
    tx.execute(
        "INSERT INTO jenis_barang (id, nama) VALUES (?1, ?2)",
        [id, nama],
    )?;
    antrekan(
        &tx,
        &Aksi {
            id: &r.aksi_id,
            jenis: "jenis_barang_baru",
            terjadi_at: r.terjadi_at.to_string(),
            pengguna_id: &r.pengguna_id,
            santri_id: None,
            isi: json!({ "jenis_barang_id": id, "nama": nama }),
        },
    )?;
    Ok(tx.commit()?)
}

fn tulis_kedatangan(tx: &Transaction<'_>, r: &RekamanScanMasuk) -> Result<(), GalatPenyimpanan> {
    tx.execute(
        "INSERT INTO kedatangan_aktif (id, santri_id, izin_id, kamar_id, waktu_masuk)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            r.kedatangan_id,
            r.santri_id,
            r.izin_id,
            r.kamar_id,
            r.waktu_masuk.to_string()
        ],
    )?;
    // Izin menjadi "dipakai" (KED-01), jadi tidak lagi aktif di salinan lokal.
    tx.execute("DELETE FROM izin_aktif WHERE id = ?1", [&r.izin_id])?;
    tx.execute(
        "UPDATE santri_ringkas SET jumlah_kedatangan_sistem = jumlah_kedatangan_sistem + 1
         WHERE id = ?1",
        [&r.santri_id],
    )?;
    Ok(())
}

fn tulis_penitipan(
    tx: &Transaction<'_>,
    r: &RekamanScanMasuk,
    p: &RekamanPenitipan,
) -> Result<(), GalatPenyimpanan> {
    let dititipkan_at = r.terjadi_at.to_string();
    tx.execute(
        "INSERT INTO penitipan_aktif (id, kedatangan_id, loker_id, kode_tanda_terima,
             dititipkan_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            p.id,
            r.kedatangan_id,
            p.loker_id,
            p.kode_tanda_terima,
            dititipkan_at
        ],
    )?;
    tulis_barang(tx, p)
}

fn tulis_barang(tx: &Transaction<'_>, p: &RekamanPenitipan) -> Result<(), GalatPenyimpanan> {
    for (id, barang) in &p.barang {
        tx.execute(
            "INSERT INTO barang_titipan (id, penitipan_id, jenis_barang_id, jumlah, keterangan)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                p.id,
                barang.jenis_barang_id,
                barang.jumlah,
                barang.keterangan
            ],
        )?;
    }
    Ok(())
}

pub(super) fn antrekan(tx: &Transaction<'_>, aksi: &Aksi<'_>) -> Result<(), GalatPenyimpanan> {
    tx.execute(
        "INSERT INTO antrean_aksi (id, jenis, terjadi_at, pengguna_id, santri_id, isi)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            aksi.id,
            aksi.jenis,
            aksi.terjadi_at,
            aksi.pengguna_id,
            aksi.santri_id,
            aksi.isi.to_string()
        ],
    )?;
    Ok(())
}

fn aksi_scan_masuk(r: &RekamanScanMasuk) -> Aksi<'_> {
    Aksi {
        id: &r.aksi_id,
        jenis: "scan_masuk",
        terjadi_at: r.terjadi_at.to_string(),
        pengguna_id: &r.pengguna_id,
        santri_id: Some(&r.santri_id),
        isi: json!({ "kedatangan_id": r.kedatangan_id, "santri_id": r.santri_id,
                     "izin_id": r.izin_id, "kamar_id": r.kamar_id,
                     "penitipan": r.penitipan.as_ref().map(isi_penitipan) }),
    }
}

fn isi_penitipan(p: &RekamanPenitipan) -> Value {
    let barang: Vec<Value> = p
        .barang
        .iter()
        .map(|(id, b)| {
            json!({ "id": id, "jenis_barang_id": b.jenis_barang_id, "jumlah": b.jumlah,
                    "keterangan": b.keterangan })
        })
        .collect();
    json!({ "id": p.id, "loker_id": p.loker_id, "kode_tanda_terima": p.kode_tanda_terima,
            "barang": barang })
}
