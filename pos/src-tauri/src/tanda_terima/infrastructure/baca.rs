//! Penitipan aktif santri beserta identitas dan barangnya, dari salinan lokal.

use std::sync::Mutex;

use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row};

use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::tanda_terima::domain::{BarangTercetak, DataTandaTerima, SumberTandaTerima};

const PENITIPAN: &str = "
    SELECT p.id, p.kode_tanda_terima, s.nomor_santri, s.nama, l.kode, p.dititipkan_at
    FROM penitipan_aktif p
    JOIN kedatangan_aktif k ON k.id = p.kedatangan_id
    JOIN santri_ringkas s ON s.id = k.santri_id
    JOIN loker l ON l.id = p.loker_id
    WHERE k.santri_id = ?1";

const BARANG: &str = "
    SELECT j.nama, b.jumlah, b.keterangan
    FROM barang_titipan b JOIN jenis_barang j ON j.id = b.jenis_barang_id
    WHERE b.penitipan_id = ?1 ORDER BY lower(j.nama), b.id";

pub struct SumberTandaTerimaSqlite<'a> {
    pub database: &'a Mutex<Connection>,
}

impl SumberTandaTerima for SumberTandaTerimaSqlite<'_> {
    async fn tanda_terima(
        &self,
        santri_id: &str,
    ) -> Result<Option<DataTandaTerima>, GalatPenyimpanan> {
        let koneksi = self
            .database
            .lock()
            .map_err(|_| GalatPenyimpanan::Terkunci)?;
        baca(&koneksi, santri_id)
    }
}

fn baca(
    koneksi: &Connection,
    santri_id: &str,
) -> Result<Option<DataTandaTerima>, GalatPenyimpanan> {
    let mut perintah = koneksi.prepare(PENITIPAN)?;
    let Some((penitipan_id, mut data)) = perintah.query_row([santri_id], penitipan).optional()?
    else {
        return Ok(None);
    };
    let mut perintah = koneksi.prepare(BARANG)?;
    let barang = perintah.query_map([&penitipan_id], barang)?;
    data.barang = barang.collect::<Result<_, _>>()?;
    Ok(Some(data))
}

fn penitipan(baris: &Row<'_>) -> rusqlite::Result<(String, DataTandaTerima)> {
    let teks: String = baris.get(5)?;
    let dititipkan_at = teks.parse().map_err(|galat| {
        rusqlite::Error::FromSqlConversionFailure(5, Type::Text, Box::new(galat))
    })?;
    let data = DataTandaTerima {
        kode: baris.get(1)?,
        nomor_santri: baris.get(2)?,
        nama: baris.get(3)?,
        loker_kode: baris.get(4)?,
        barang: Vec::new(),
        dititipkan_at,
    };
    Ok((baris.get(0)?, data))
}

fn barang(baris: &Row<'_>) -> rusqlite::Result<BarangTercetak> {
    Ok(BarangTercetak {
        jenis: baris.get(0)?,
        jumlah: baris.get(1)?,
        keterangan: baris.get(2)?,
    })
}
