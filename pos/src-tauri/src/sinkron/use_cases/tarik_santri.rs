//! OFF-03: saat online, santri yang di-scan ditarik dulu dari server sebelum pengecekan scan.

use crate::sinkron::domain::GagalSinkron;
use crate::sinkron::port::{PenyimpananAntrean, PenyimpananSalinan, ServerSinkron};

pub struct TarikSantri<'a, S, L> {
    server: &'a S,
    lokal: &'a L,
}

impl<'a, S, L> TarikSantri<'a, S, L>
where
    S: ServerSinkron + Sync,
    L: PenyimpananAntrean + PenyimpananSalinan + Sync,
{
    pub fn new(server: &'a S, lokal: &'a L) -> Self {
        Self { server, lokal }
    }

    /// Selama antrean belum terkirim, data lokal lebih baru daripada server, jadi tidak diganti.
    /// Tanpa jaringan, scan tetap berjalan dengan salinan lokal (OFF-01).
    pub async fn jalankan(&self, santri_id: &str) -> Result<(), GagalSinkron> {
        if self.lokal.jumlah_antrean().await? > 0 {
            return Ok(());
        }
        match ganti_dari_server(self.server, self.lokal, santri_id).await {
            Err(GagalSinkron::TidakTerjangkau) => Ok(()),
            hasil => hasil,
        }
    }
}

/// Keadaan lokal santri diganti keadaan server; santri yang tidak ada lagi di server dibuang.
pub(super) async fn ganti_dari_server<S, L>(
    server: &S,
    lokal: &L,
    santri_id: &str,
) -> Result<(), GagalSinkron>
where
    S: ServerSinkron + Sync,
    L: PenyimpananSalinan + Sync,
{
    match server.santri(santri_id).await? {
        Some(data) => lokal.ganti_santri(&data).await?,
        None => lokal.hapus_santri(santri_id).await?,
    }
    Ok(())
}
