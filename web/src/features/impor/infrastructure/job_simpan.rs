//! Job antrean penyimpan santri dari batch impor (IMP-04 s.d. IMP-06, D-70). Hanya membawa ID
//! batch. Tiap baris disimpan dalam transaksinya sendiri, jadi job aman diulang: baris yang sudah
//! disimpan tidak lagi berstatus `terbaca`.

use laravel::db;
use laravel::queue::{Queueable, job};

use crate::bersama::Tanggal;
use crate::features::dpd::infrastructure::RepositoriDpdDatabase;
use crate::features::impor::use_cases::{PortSimpanBaris, SimpanBarisLama, SimpanBatchImpor};
use crate::features::santri::infrastructure::{
    RepositoriKunciDihapusDatabase, RepositoriSantriLamaDatabase, RepositoriUrutanNomorDatabase,
};
use crate::features::santri::use_cases::BuatNomorSantri;
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::waktu::sekarang;

use super::RepositoriImporDatabase;

type PenyimpanBaris = SimpanBarisLama<
    RepositoriWilayahDatabase,
    RepositoriUrutanNomorDatabase,
    RepositoriDpdDatabase,
    RepositoriSantriLamaDatabase,
    RepositoriImporDatabase,
    RepositoriKunciDihapusDatabase,
>;

fn penyimpan_baris() -> PenyimpanBaris {
    SimpanBarisLama::new(PortSimpanBaris {
        wilayah: RepositoriWilayahDatabase,
        nomor: BuatNomorSantri::new(RepositoriUrutanNomorDatabase),
        dpd: RepositoriDpdDatabase,
        santri: RepositoriSantriLamaDatabase,
        impor: RepositoriImporDatabase,
        kunci: RepositoriKunciDihapusDatabase,
    })
}

#[derive(Queueable)]
pub struct SimpanSantriImporJob {
    pub batch_id: String,
}

#[job(name = "impor.simpan_santri")]
impl SimpanSantriImporJob {
    async fn handle(self) -> laravel::Result<()> {
        let hari_ini = Tanggal::wib_pada(sekarang());
        let batch = SimpanBatchImpor::new(RepositoriImporDatabase);
        let simpan = penyimpan_baris();
        for baris in batch.baris_urut(&self.batch_id).await? {
            db::transaction(async |_| Ok(simpan.jalankan(&baris, hari_ini).await?)).await?;
        }
        Ok(batch.selesai(&self.batch_id).await?)
    }
}
