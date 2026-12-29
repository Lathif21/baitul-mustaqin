//! Pembacaan kedatangan aktif santri beserta penitipannya untuk scan keluar (KED-02, TTP-03).

use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row};

use super::baca::{semua, waktu};
use crate::kedatangan::domain::{BarangLokal, KedatanganAktifLokal, PenitipanLokal};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

const KEDATANGAN_AKTIF: &str = "
    SELECT k.id, k.santri_id, km.nomor, k.waktu_masuk, p.id, p.kode_tanda_terima, l.kode
    FROM kedatangan_aktif k
    JOIN kamar km ON km.id = k.kamar_id
    LEFT JOIN penitipan_aktif p ON p.kedatangan_id = k.id
    LEFT JOIN loker l ON l.id = p.loker_id
    WHERE k.santri_id = ?1";

const BARANG: &str = "
    SELECT j.nama, b.jumlah, b.keterangan
    FROM barang_titipan b JOIN jenis_barang j ON j.id = b.jenis_barang_id
    WHERE b.penitipan_id = ?1 ORDER BY lower(j.nama), b.id";

pub fn kedatangan_aktif(
    koneksi: &Connection,
    santri_id: &str,
) -> Result<Option<KedatanganAktifLokal>, GalatPenyimpanan> {
    let mut perintah = koneksi.prepare(KEDATANGAN_AKTIF)?;
    let Some(mut kedatangan) = perintah.query_row([santri_id], kedatangan).optional()? else {
        return Ok(None);
    };
    if let Some(penitipan) = &mut kedatangan.penitipan {
        penitipan.barang = semua(koneksi.prepare(BARANG)?, [&penitipan.id], barang)?;
    }
    Ok(Some(kedatangan))
}

fn kedatangan(baris: &Row<'_>) -> rusqlite::Result<KedatanganAktifLokal> {
    let waktu_masuk = waktu(baris, 3)?.ok_or(rusqlite::Error::InvalidColumnType(
        3,
        "waktu_masuk".into(),
        Type::Null,
    ))?;
    Ok(KedatanganAktifLokal {
        id: baris.get(0)?,
        santri_id: baris.get(1)?,
        kamar_nomor: baris.get(2)?,
        waktu_masuk,
        penitipan: penitipan(baris)?,
    })
}

/// Barangnya dibaca terpisah setelah baris kedatangan.
fn penitipan(baris: &Row<'_>) -> rusqlite::Result<Option<PenitipanLokal>> {
    let Some(id) = baris.get::<_, Option<String>>(4)? else {
        return Ok(None);
    };
    Ok(Some(PenitipanLokal {
        id,
        kode_tanda_terima: baris.get(5)?,
        loker_kode: baris.get(6)?,
        barang: Vec::new(),
    }))
}

fn barang(baris: &Row<'_>) -> rusqlite::Result<BarangLokal> {
    Ok(BarangLokal {
        jenis: baris.get(0)?,
        jumlah: baris.get(1)?,
        keterangan: baris.get(2)?,
    })
}
