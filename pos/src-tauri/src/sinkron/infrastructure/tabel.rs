//! Satu baris API tarik per tabel lokal. Kolom sama dengan server (database.md), waktu disimpan
//! sebagai RFC 3339 UTC.

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use super::baris::{angka, is_benar, teks, waktu};
use crate::sinkron::domain::TabelTarik;

pub(super) fn terapkan_baris(
    db: &Connection,
    tabel: TabelTarik,
    v: &Value,
) -> rusqlite::Result<()> {
    match tabel {
        TabelTarik::Santri => santri(db, v),
        TabelTarik::Kamar => kamar(db, v),
        TabelTarik::Loker => loker(db, v),
        TabelTarik::JenisBarang => jenis_barang(db, v),
        TabelTarik::JenisBarangAlias => alias(db, v),
        TabelTarik::Izin => izin(db, v),
        TabelTarik::Kedatangan => kedatangan(db, v),
        TabelTarik::Penitipan => penitipan(db, v),
    }
}

const SANTRI: &str = "INSERT INTO santri_ringkas (id, nomor_santri, nama, jenis_kelamin,
         tanggal_lahir, status_nik, jumlah_kedatangan_sebelumnya, jumlah_kedatangan_sistem,
         keluar_terakhir_at)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
     ON CONFLICT (id) DO UPDATE SET nomor_santri = excluded.nomor_santri, nama = excluded.nama,
         jenis_kelamin = excluded.jenis_kelamin, tanggal_lahir = excluded.tanggal_lahir,
         status_nik = excluded.status_nik,
         jumlah_kedatangan_sebelumnya = excluded.jumlah_kedatangan_sebelumnya,
         jumlah_kedatangan_sistem = excluded.jumlah_kedatangan_sistem,
         keluar_terakhir_at = excluded.keluar_terakhir_at";

/// Santri yang dihapus atau digabung dibuang beserta izin, kedatangan, dan catatan fotonya.
fn santri(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    if is_benar(v, "dihapus") {
        db.execute("DELETE FROM santri_ringkas WHERE id = ?1", [teks(v, "id")])?;
        return Ok(());
    }
    let nilai = params![
        teks(v, "id"),
        teks(v, "nomor_santri"),
        teks(v, "nama"),
        teks(v, "jenis_kelamin"),
        teks(v, "tanggal_lahir"),
        teks(v, "status_nik"),
        angka(v, "jumlah_kedatangan_sebelumnya"),
        angka(v, "jumlah_kedatangan_sistem").unwrap_or(0),
        waktu(v, "keluar_terakhir_at"),
    ];
    db.execute(SANTRI, nilai)?;
    Ok(())
}

fn kamar(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO kamar (id, nomor, jenis_kelamin, aktif) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (id) DO UPDATE SET nomor = excluded.nomor,
             jenis_kelamin = excluded.jenis_kelamin, aktif = excluded.aktif",
        params![
            teks(v, "id"),
            teks(v, "nomor"),
            teks(v, "jenis_kelamin"),
            is_benar(v, "aktif")
        ],
    )?;
    Ok(())
}

fn loker(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO loker (id, kode, jenis_kelamin) VALUES (?1, ?2, ?3)
         ON CONFLICT (id) DO UPDATE SET kode = excluded.kode,
             jenis_kelamin = excluded.jenis_kelamin",
        params![teks(v, "id"), teks(v, "kode"), teks(v, "jenis_kelamin")],
    )?;
    Ok(())
}

/// Jenis barang lokal dengan nama sama tetapi ID lain (dibuat offline) digabung ke ID server.
fn jenis_barang(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    let (id, nama) = (teks(v, "id"), teks(v, "nama"));
    let kembar: Option<String> = db
        .query_row(
            "SELECT id FROM jenis_barang WHERE lower(trim(nama)) = lower(trim(?1)) AND id <> ?2",
            params![nama, id],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(kembar) = kembar {
        db.execute("DELETE FROM jenis_barang WHERE id = ?1", [&kembar])?;
        arahkan_barang(db, &kembar, id)?;
    }
    db.execute(
        "INSERT INTO jenis_barang (id, nama) VALUES (?1, ?2)
         ON CONFLICT (id) DO UPDATE SET nama = excluded.nama",
        params![id, nama],
    )?;
    Ok(())
}

/// D-92: alias langsung diterapkan; barang lokal pindah ke jenis tujuan dan alias dibuang.
fn alias(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    let id = teks(v, "id").unwrap_or_default();
    arahkan_barang(db, id, teks(v, "jenis_barang_id"))?;
    db.execute("DELETE FROM jenis_barang WHERE id = ?1", [id])?;
    Ok(())
}

/// Barang lokal dan isi aksi yang belum terkirim ikut pindah ke ID jenis barang tujuan (D-92).
/// ID adalah UUID dalam tanda kutip JSON, jadi penggantian teks tidak mengenai nilai lain.
fn arahkan_barang(db: &Connection, dari: &str, ke: Option<&str>) -> rusqlite::Result<()> {
    db.execute(
        "UPDATE barang_titipan SET jenis_barang_id = ?2 WHERE jenis_barang_id = ?1",
        params![dari, ke],
    )?;
    let Some(ke) = ke else {
        return Ok(());
    };
    db.execute(
        "UPDATE antrean_aksi SET isi = replace(isi, ?1, ?2) WHERE instr(isi, ?1) > 0",
        params![format!("\"{dari}\""), format!("\"{ke}\"")],
    )?;
    Ok(())
}

/// Hanya izin aktif yang disimpan; izin yang terpakai, dicabut, atau batal dibuang.
fn izin(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    if teks(v, "status").is_some_and(|status| status != "aktif") {
        db.execute("DELETE FROM izin_aktif WHERE id = ?1", [teks(v, "id")])?;
        return Ok(());
    }
    db.execute(
        "INSERT INTO izin_aktif (id, santri_id, diterbitkan_at, kedaluwarsa_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (id) DO UPDATE SET santri_id = excluded.santri_id,
             diterbitkan_at = excluded.diterbitkan_at, kedaluwarsa_at = excluded.kedaluwarsa_at",
        params![
            teks(v, "id"),
            teks(v, "santri_id"),
            waktu(v, "diterbitkan_at"),
            waktu(v, "kedaluwarsa_at")
        ],
    )?;
    Ok(())
}

const KEDATANGAN: &str = "INSERT INTO kedatangan_aktif (id, santri_id, izin_id, kamar_id,
         waktu_masuk)
     VALUES (?1, ?2, ?3, ?4, ?5)
     ON CONFLICT (id) DO UPDATE SET santri_id = excluded.santri_id, izin_id = excluded.izin_id,
         kamar_id = excluded.kamar_id, waktu_masuk = excluded.waktu_masuk";

/// Hanya kedatangan yang belum keluar; satu kedatangan aktif per santri, versi server menang.
fn kedatangan(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    let (id, santri_id) = (teks(v, "id"), teks(v, "santri_id"));
    if waktu(v, "waktu_keluar").is_some() {
        db.execute("DELETE FROM kedatangan_aktif WHERE id = ?1", [id])?;
        return Ok(());
    }
    db.execute(
        "DELETE FROM kedatangan_aktif WHERE santri_id = ?1 AND id <> ?2",
        params![santri_id, id],
    )?;
    db.execute(
        KEDATANGAN,
        params![
            id,
            santri_id,
            teks(v, "izin_id"),
            teks(v, "kamar_id"),
            waktu(v, "waktu_masuk")
        ],
    )?;
    Ok(())
}

const PENITIPAN: &str = "INSERT INTO penitipan_aktif (id, kedatangan_id, loker_id,
         kode_tanda_terima, dititipkan_at)
     VALUES (?1, ?2, ?3, ?4, ?5)
     ON CONFLICT (id) DO UPDATE SET kedatangan_id = excluded.kedatangan_id,
         loker_id = excluded.loker_id, kode_tanda_terima = excluded.kode_tanda_terima,
         dititipkan_at = excluded.dititipkan_at";

const BARANG: &str = "INSERT INTO barang_titipan (id, penitipan_id, jenis_barang_id, jumlah,
         keterangan)
     VALUES (?1, ?2, ?3, ?4, ?5)";

/// Hanya penitipan yang belum diambil, dengan daftar barang terbaru dari server.
fn penitipan(db: &Connection, v: &Value) -> rusqlite::Result<()> {
    let id = teks(v, "id");
    if waktu(v, "diambil_at").is_some() {
        db.execute("DELETE FROM penitipan_aktif WHERE id = ?1", [id])?;
        return Ok(());
    }
    db.execute(
        PENITIPAN,
        params![
            id,
            teks(v, "kedatangan_id"),
            teks(v, "loker_id"),
            teks(v, "kode_tanda_terima"),
            waktu(v, "dititipkan_at")
        ],
    )?;
    ganti_barang(db, id, &v["barang"])
}

fn ganti_barang(
    db: &Connection,
    penitipan_id: Option<&str>,
    barang: &Value,
) -> rusqlite::Result<()> {
    db.execute(
        "DELETE FROM barang_titipan WHERE penitipan_id = ?1",
        [penitipan_id],
    )?;
    for satu in barang.as_array().into_iter().flatten() {
        db.execute(
            BARANG,
            params![
                teks(satu, "id"),
                penitipan_id,
                teks(satu, "jenis_barang_id"),
                angka(satu, "jumlah"),
                teks(satu, "keterangan")
            ],
        )?;
    }
    Ok(())
}
