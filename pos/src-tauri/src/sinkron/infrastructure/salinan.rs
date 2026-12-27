//! Menerapkan halaman API tarik ke salinan lokal (OFF-01, OFF-03). Server adalah otoritas: baris
//! menimpa salinan lokal. Baris yang melanggar constraint lokal (misalnya induknya sudah tidak
//! ada) dilewati, agar satu baris tidak menahan cursor tabel selamanya.

use rusqlite::{ErrorCode, OptionalExtension, Transaction, params};
use serde_json::Value;

use super::LokalSqlite;
use super::baris::teks;
use super::tabel::terapkan_baris;
use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::sinkron::domain::{DataSantri, HalamanTarik, TabelTarik};
use crate::sinkron::port::PenyimpananSalinan;

type HasilLokal<T> = Result<T, GalatPenyimpanan>;

impl PenyimpananSalinan for LokalSqlite<'_> {
    async fn cursor(&self, tabel: TabelTarik) -> HasilLokal<Option<String>> {
        let koneksi = self.koneksi()?;
        let cursor = koneksi
            .query_row(
                "SELECT cursor FROM status_sinkron WHERE tabel = ?1",
                params![tabel.nama()],
                |r| r.get(0),
            )
            .optional()?;
        Ok(cursor)
    }

    async fn terapkan(&self, tabel: TabelTarik, halaman: &HalamanTarik) -> HasilLokal<()> {
        let mut koneksi = self.koneksi()?;
        let mut tx = koneksi.transaction()?;
        if tabel == TabelTarik::JenisBarang {
            // Jenis barang lokal bernama sama digabung ke ID server sebelum commit.
            tx.execute_batch("PRAGMA defer_foreign_keys = ON")?;
        }
        for baris in &halaman.baris {
            terapkan_aman(&mut tx, tabel, baris)?;
        }
        if let Some(cursor) = &halaman.cursor {
            simpan_cursor(&tx, tabel, cursor)?;
        }
        tx.commit()?;
        Ok(())
    }

    async fn ganti_santri(&self, data: &DataSantri) -> HasilLokal<()> {
        let mut koneksi = self.koneksi()?;
        let mut tx = koneksi.transaction()?;
        if let Some(santri_id) = teks(&data.santri, "id") {
            tx.execute("DELETE FROM izin_aktif WHERE santri_id = ?1", [santri_id])?;
            tx.execute(
                "DELETE FROM kedatangan_aktif WHERE santri_id = ?1",
                [santri_id],
            )?;
        }
        terapkan_aman(&mut tx, TabelTarik::Santri, &data.santri)?;
        terapkan_keadaan(&mut tx, data)?;
        tx.commit()?;
        Ok(())
    }

    async fn hapus_santri(&self, santri_id: &str) -> HasilLokal<()> {
        let koneksi = self.koneksi()?;
        koneksi.execute("DELETE FROM santri_ringkas WHERE id = ?1", [santri_id])?;
        Ok(())
    }
}

/// Izin, kedatangan, lalu penitipan: induk lebih dulu.
fn terapkan_keadaan(tx: &mut Transaction<'_>, data: &DataSantri) -> HasilLokal<()> {
    let bagian = [
        (TabelTarik::Izin, &data.izin),
        (TabelTarik::Kedatangan, &data.kedatangan),
        (TabelTarik::Penitipan, &data.penitipan),
    ];
    for (tabel, daftar) in bagian {
        for baris in daftar {
            terapkan_aman(tx, tabel, baris)?;
        }
    }
    Ok(())
}

fn simpan_cursor(tx: &Transaction<'_>, tabel: TabelTarik, cursor: &str) -> HasilLokal<()> {
    tx.execute(
        "INSERT INTO status_sinkron (tabel, cursor) VALUES (?1, ?2)
         ON CONFLICT (tabel) DO UPDATE SET cursor = excluded.cursor",
        params![tabel.nama(), cursor],
    )?;
    Ok(())
}

/// Satu baris dalam savepoint: gagal karena constraint dibatalkan sendiri lalu dilewati.
fn terapkan_aman(tx: &mut Transaction<'_>, tabel: TabelTarik, baris: &Value) -> HasilLokal<()> {
    let savepoint = tx.savepoint()?;
    match terapkan_baris(&savepoint, tabel, baris) {
        Ok(()) => Ok(savepoint.commit()?),
        Err(galat) if is_pelanggaran(&galat) => Ok(()),
        Err(galat) => Err(galat.into()),
    }
}

fn is_pelanggaran(galat: &rusqlite::Error) -> bool {
    matches!(galat, rusqlite::Error::SqliteFailure(dasar, _)
        if dasar.code == ErrorCode::ConstraintViolation)
}
