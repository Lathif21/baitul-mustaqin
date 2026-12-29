//! Satu baris `pengaturan_perangkat` (D-93).

use jiff::Timestamp;
use rusqlite::{OptionalExtension, Row, params};

use super::LokalSqlite;
use crate::penyimpanan::infrastructure::GalatPenyimpanan;
use crate::sinkron::domain::{PengaturanPerangkat, Perangkat};
use crate::sinkron::port::PenyimpananPengaturan;

type HasilLokal<T> = Result<T, GalatPenyimpanan>;

const SIMPAN: &str = "INSERT INTO pengaturan_perangkat
         (id, alamat_server, perangkat_id, nama_perangkat, sinkron_terakhir_at)
     VALUES (1, ?1, ?2, ?3, ?4)
     ON CONFLICT (id) DO UPDATE SET alamat_server = excluded.alamat_server,
         perangkat_id = excluded.perangkat_id, nama_perangkat = excluded.nama_perangkat,
         sinkron_terakhir_at = excluded.sinkron_terakhir_at";

impl PenyimpananPengaturan for LokalSqlite<'_> {
    async fn baca_pengaturan(&self) -> HasilLokal<Option<PengaturanPerangkat>> {
        let koneksi = self.koneksi()?;
        let pengaturan = koneksi
            .query_row(
                "SELECT alamat_server, perangkat_id, nama_perangkat, sinkron_terakhir_at
                 FROM pengaturan_perangkat WHERE id = 1",
                [],
                baca_baris,
            )
            .optional()?;
        Ok(pengaturan)
    }

    async fn simpan_pengaturan(&self, pengaturan: &PengaturanPerangkat) -> HasilLokal<()> {
        let koneksi = self.koneksi()?;
        let sinkron = pengaturan
            .sinkron_terakhir_at
            .map(|waktu| waktu.to_string());
        let perangkat = &pengaturan.perangkat;
        let nilai = params![
            pengaturan.alamat_server,
            perangkat.id,
            perangkat.nama,
            sinkron
        ];
        koneksi.execute(SIMPAN, nilai)?;
        Ok(())
    }

    async fn catat_sinkron(&self, sekarang: Timestamp) -> HasilLokal<()> {
        let koneksi = self.koneksi()?;
        koneksi.execute(
            "UPDATE pengaturan_perangkat SET sinkron_terakhir_at = ?1 WHERE id = 1",
            params![sekarang.to_string()],
        )?;
        Ok(())
    }
}

fn baca_baris(baris: &Row<'_>) -> rusqlite::Result<PengaturanPerangkat> {
    let sinkron: Option<String> = baris.get(3)?;
    Ok(PengaturanPerangkat {
        alamat_server: baris.get(0)?,
        perangkat: Perangkat {
            id: baris.get(1)?,
            nama: baris.get(2)?,
        },
        sinkron_terakhir_at: sinkron.and_then(|teks| teks.parse().ok()),
    })
}
