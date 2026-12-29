//! Antrean aksi dan daftar perlu ditinjau (OFF-02).

use jiff::Timestamp;
use rusqlite::{OptionalExtension, Row, Transaction, params};
use serde_json::Value;

use super::LokalSqlite;
use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::sinkron::domain::{AksiAntre, AksiDitolak, HasilAksi, HasilKirim};
use crate::sinkron::port::PenyimpananAntrean;

type HasilLokal<T> = Result<T, GalatPenyimpanan>;

const BACA_ANTREAN: &str = "SELECT id, jenis, terjadi_at, pengguna_id, isi, santri_id
     FROM antrean_aksi
     ORDER BY urutan LIMIT ?1";

const PINDAH_KE_TINJAUAN: &str =
    "INSERT OR REPLACE INTO perlu_ditinjau (id, jenis, terjadi_at, isi, kode, ditolak_at)
     SELECT id, jenis, terjadi_at, isi, ?2, ?3 FROM antrean_aksi WHERE id = ?1";

impl PenyimpananAntrean for LokalSqlite<'_> {
    async fn antrean(&self, batas: usize) -> HasilLokal<Vec<AksiAntre>> {
        let koneksi = self.koneksi()?;
        let batas = i64::try_from(batas).unwrap_or(i64::MAX);
        let mut perintah = koneksi.prepare(BACA_ANTREAN)?;
        let baris = perintah.query_map(params![batas], baca_aksi)?;
        Ok(baris.collect::<Result<_, _>>()?)
    }

    async fn jumlah_antrean(&self) -> HasilLokal<u32> {
        let koneksi = self.koneksi()?;
        let jumlah = koneksi.query_row("SELECT count(*) FROM antrean_aksi", [], |r| r.get(0))?;
        Ok(jumlah)
    }

    /// Satu transaksi untuk satu balasan server, agar aksi tidak hilang dan tidak ganda.
    async fn selesaikan(&self, hasil: &[HasilKirim], sekarang: Timestamp) -> HasilLokal<()> {
        let mut koneksi = self.koneksi()?;
        let tx = koneksi.transaction()?;
        for satu in hasil {
            selesaikan_satu(&tx, satu, sekarang)?;
        }
        tx.commit()?;
        Ok(())
    }

    async fn santri_kedatangan(&self, kedatangan_id: &str) -> HasilLokal<Option<String>> {
        let koneksi = self.koneksi()?;
        let santri = koneksi
            .query_row(
                "SELECT santri_id FROM kedatangan_aktif WHERE id = ?1",
                params![kedatangan_id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(santri)
    }

    async fn perlu_ditinjau(&self) -> HasilLokal<Vec<AksiDitolak>> {
        let koneksi = self.koneksi()?;
        let mut perintah = koneksi.prepare(
            "SELECT id, jenis, terjadi_at, kode FROM perlu_ditinjau ORDER BY terjadi_at, id",
        )?;
        let baris = perintah.query_map([], baca_ditolak)?;
        Ok(baris.collect::<Result<_, _>>()?)
    }

    async fn hapus_tinjauan(&self, aksi_id: &str) -> HasilLokal<()> {
        let koneksi = self.koneksi()?;
        koneksi.execute("DELETE FROM perlu_ditinjau WHERE id = ?1", params![aksi_id])?;
        Ok(())
    }
}

fn selesaikan_satu(tx: &Transaction<'_>, satu: &HasilKirim, sekarang: Timestamp) -> HasilLokal<()> {
    if let HasilAksi::Ditolak { kode } = &satu.hasil {
        let waktu = sekarang.to_string();
        tx.execute(PINDAH_KE_TINJAUAN, params![satu.id, kode, waktu])?;
    }
    tx.execute("DELETE FROM antrean_aksi WHERE id = ?1", params![satu.id])?;
    Ok(())
}

fn baca_aksi(baris: &Row<'_>) -> rusqlite::Result<AksiAntre> {
    let isi: String = baris.get(4)?;
    Ok(AksiAntre {
        id: baris.get(0)?,
        jenis: baris.get(1)?,
        terjadi_at: baris.get(2)?,
        pengguna_id: baris.get(3)?,
        isi: serde_json::from_str(&isi).unwrap_or(Value::Null),
        santri_id: baris.get(5)?,
    })
}

fn baca_ditolak(baris: &Row<'_>) -> rusqlite::Result<AksiDitolak> {
    Ok(AksiDitolak {
        id: baris.get(0)?,
        jenis: baris.get(1)?,
        terjadi_at: baris.get(2)?,
        kode: baris.get(3)?,
    })
}
