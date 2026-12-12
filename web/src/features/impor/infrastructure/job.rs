//! Job antrean pembaca file impor (IMP-01): membaca dan menormalisasi baris, lalu mencocokkan
//! kab/kota (IMP-03). Hanya membawa ID batch, tanpa data pribadi. Job ini menjadi titik rakit
//! adaptor, seperti handler.

use laravel::queue::{Queueable, job};

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::impor::domain::AntreanImpor;
use crate::features::impor::use_cases::{BacaFileImpor, CocokkanKabkota};
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::waktu::sekarang;

use super::job_simpan::SimpanSantriImporJob;
use super::{
    PembacaLembarCalamine, PenyimpanFileImporDisk, RepositoriImporDatabase,
    RepositoriPencocokanDatabase,
};

#[derive(Queueable)]
pub struct BacaFileImporJob {
    pub batch_id: String,
}

#[job(name = "impor.baca_file")]
impl BacaFileImporJob {
    async fn handle(self) -> laravel::Result<()> {
        let baca = BacaFileImpor::new(
            PenyimpanFileImporDisk,
            RepositoriImporDatabase,
            PembacaLembarCalamine,
        );
        baca.jalankan(&self.batch_id, Tanggal::wib_pada(sekarang()))
            .await?;
        let cocokkan =
            CocokkanKabkota::new(RepositoriPencocokanDatabase, RepositoriWilayahDatabase);
        Ok(cocokkan.jalankan(&self.batch_id).await?)
    }
}

pub struct AntreanImporDatabase;

impl AntreanImpor for AntreanImporDatabase {
    /// Di dalam transaksi, job baru masuk antrean setelah transaksi berhasil.
    async fn kirim_baca(&self, batch_id: &str) -> Result<(), GalatPenyimpanan> {
        let job = BacaFileImporJob {
            batch_id: batch_id.to_owned(),
        };
        job.dispatch().await.map_err(GalatPenyimpanan::dari)?;
        Ok(())
    }

    async fn kirim_simpan(&self, batch_id: &str) -> Result<(), GalatPenyimpanan> {
        let job = SimpanSantriImporJob {
            batch_id: batch_id.to_owned(),
        };
        job.dispatch().await.map_err(GalatPenyimpanan::dari)?;
        Ok(())
    }
}
