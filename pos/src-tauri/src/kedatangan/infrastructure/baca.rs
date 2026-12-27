//! Pembacaan salinan lokal untuk scan masuk.

use jiff::Timestamp;
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Params, Row, Statement};

use crate::kedatangan::domain::{
    IzinLokal, JenisBarang, JenisKelamin, Kamar, KeadaanSantriLokal, LokerLokal,
};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

const KEADAAN_SANTRI: &str = "
    SELECT s.id, s.jenis_kelamin, s.status_nik <> 'belum_diisi', s.keluar_terakhir_at,
           EXISTS (SELECT 1 FROM kedatangan_aktif k WHERE k.santri_id = s.id),
           i.id, i.kedaluwarsa_at
    FROM santri_ringkas s
    LEFT JOIN izin_aktif i ON i.id = (SELECT id FROM izin_aktif WHERE santri_id = s.id
                                      ORDER BY kedaluwarsa_at DESC LIMIT 1)
    WHERE s.id = ?1";

const KAMAR: &str =
    "SELECT id, nomor FROM kamar WHERE jenis_kelamin = ?1 AND aktif = 1 ORDER BY nomor, id";

const LOKER: &str = "
    SELECT l.id, l.kode, (SELECT count(*) FROM penitipan_aktif p WHERE p.loker_id = l.id)
    FROM loker l WHERE l.jenis_kelamin = ?1 ORDER BY l.kode";

const JENIS_BARANG: &str = "SELECT id, nama FROM jenis_barang ORDER BY lower(nama), id";

pub fn keadaan_santri(
    koneksi: &Connection,
    santri_id: &str,
) -> Result<Option<KeadaanSantriLokal>, GalatPenyimpanan> {
    let mut perintah = koneksi.prepare(KEADAAN_SANTRI)?;
    Ok(perintah.query_row([santri_id], keadaan).optional()?)
}

pub fn kamar(koneksi: &Connection, jk: JenisKelamin) -> Result<Vec<Kamar>, GalatPenyimpanan> {
    let baris = |b: &Row<'_>| {
        Ok(Kamar {
            id: b.get(0)?,
            nomor: b.get(1)?,
        })
    };
    semua(koneksi.prepare(KAMAR)?, [kode_jk(jk)], baris)
}

pub fn loker(koneksi: &Connection, jk: JenisKelamin) -> Result<Vec<LokerLokal>, GalatPenyimpanan> {
    let baris = |b: &Row<'_>| {
        Ok(LokerLokal {
            id: b.get(0)?,
            kode: b.get(1)?,
            penitipan_aktif: b.get(2)?,
        })
    };
    semua(koneksi.prepare(LOKER)?, [kode_jk(jk)], baris)
}

pub fn jenis_barang(koneksi: &Connection) -> Result<Vec<JenisBarang>, GalatPenyimpanan> {
    let baris = |b: &Row<'_>| {
        Ok(JenisBarang {
            id: b.get(0)?,
            nama: b.get(1)?,
        })
    };
    semua(koneksi.prepare(JENIS_BARANG)?, [], baris)
}

pub(super) fn semua<T>(
    mut perintah: Statement<'_>,
    nilai: impl Params,
    baris: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, GalatPenyimpanan> {
    let hasil = perintah.query_map(nilai, baris)?;
    Ok(hasil.collect::<Result<_, _>>()?)
}

fn keadaan(baris: &Row<'_>) -> rusqlite::Result<KeadaanSantriLokal> {
    let izin_id: Option<String> = baris.get(5)?;
    let izin_aktif = match (izin_id, waktu(baris, 6)?) {
        (Some(id), Some(kedaluwarsa_at)) => Some(IzinLokal { id, kedaluwarsa_at }),
        _ => None,
    };
    Ok(KeadaanSantriLokal {
        santri_id: baris.get(0)?,
        jenis_kelamin: jenis_kelamin(baris, 1)?,
        is_nik_valid: baris.get(2)?,
        keluar_terakhir: waktu(baris, 3)?,
        is_di_pondok: baris.get(4)?,
        izin_aktif,
    })
}

pub fn kode_jk(jenis_kelamin: JenisKelamin) -> &'static str {
    match jenis_kelamin {
        JenisKelamin::L => "L",
        JenisKelamin::P => "P",
    }
}

fn jenis_kelamin(baris: &Row<'_>, kolom: usize) -> rusqlite::Result<JenisKelamin> {
    match baris.get::<_, String>(kolom)?.as_str() {
        "L" => Ok(JenisKelamin::L),
        "P" => Ok(JenisKelamin::P),
        _ => Err(rusqlite::Error::InvalidColumnType(
            kolom,
            "jenis_kelamin".into(),
            Type::Text,
        )),
    }
}

/// Waktu tersimpan sebagai teks RFC 3339 (D-90).
pub(super) fn waktu(baris: &Row<'_>, kolom: usize) -> rusqlite::Result<Option<Timestamp>> {
    let Some(teks) = baris.get::<_, Option<String>>(kolom)? else {
        return Ok(None);
    };
    teks.parse().map(Some).map_err(|galat| {
        rusqlite::Error::FromSqlConversionFailure(kolom, Type::Text, Box::new(galat))
    })
}
