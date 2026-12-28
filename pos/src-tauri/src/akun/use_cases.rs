//! Login Admin di aplikasi pos (AUTH-06, OP-13, D-93). Online lebih dulu; hanya bila server tidak
//! terjangkau, pos memeriksa salinan verifikasi lokal yang dibuat saat login online terakhir.

use super::domain::{
    AdminServer, GagalMasukPos, PembuatHash, PenolakanServer, PercobaanMasuk, RepositoriSesiLokal,
    ServerMasuk, SesiLokal, SesiPos,
};

pub struct MasukPos<S, R, H> {
    server: S,
    sesi_lokal: R,
    hash: H,
}

impl<S: ServerMasuk, R: RepositoriSesiLokal, H: PembuatHash> MasukPos<S, R, H> {
    pub fn new(server: S, sesi_lokal: R, hash: H) -> Self {
        Self {
            server,
            sesi_lokal,
            hash,
        }
    }

    pub async fn jalankan(&self, percobaan: &PercobaanMasuk) -> Result<SesiPos, GagalMasukPos> {
        self.sesi_lokal
            .hapus_kedaluwarsa(percobaan.sekarang)
            .await?;
        let jawaban = self
            .server
            .masuk(&percobaan.username, &percobaan.password)
            .await;
        match jawaban {
            Ok(admin) => self.simpan_online(percobaan, admin).await,
            Err(PenolakanServer::TidakTerjangkau) => self.masuk_offline(percobaan).await,
            Err(PenolakanServer::KredensialSalah) => Err(GagalMasukPos::KredensialSalah),
            Err(PenolakanServer::Terkunci) => Err(GagalMasukPos::Terkunci),
            Err(PenolakanServer::Lain(kode)) => Err(GagalMasukPos::Server(kode)),
        }
    }

    /// Login online yang berhasil memperbarui salinan verifikasi offline selama 7 hari.
    async fn simpan_online(
        &self,
        percobaan: &PercobaanMasuk,
        admin: AdminServer,
    ) -> Result<SesiPos, GagalMasukPos> {
        let hash = self.hash.buat(&percobaan.password);
        let hash = hash.ok_or(GagalMasukPos::Hash)?;
        let salinan = percobaan.salinan_offline(&admin, hash);
        self.sesi_lokal.simpan(&salinan).await?;
        Ok(admin.sesi_online(percobaan.sekarang))
    }

    async fn masuk_offline(&self, percobaan: &PercobaanMasuk) -> Result<SesiPos, GagalMasukPos> {
        let sekarang = percobaan.sekarang;
        let salinan = self.sesi_lokal.baca(&percobaan.username).await?;
        let salinan = salinan.ok_or(GagalMasukPos::BelumBisaOffline)?;
        if salinan.is_terkunci(sekarang) {
            return Err(GagalMasukPos::Terkunci);
        }
        if sekarang >= salinan.berlaku_sampai {
            return Err(GagalMasukPos::BelumBisaOffline);
        }
        if self.hash.cocok(&percobaan.password, &salinan.hash) {
            self.sesi_lokal.simpan(&salinan.setelah_berhasil()).await?;
            return Ok(salinan.sesi(sekarang));
        }
        self.catat_gagal(&salinan, percobaan).await
    }

    async fn catat_gagal(
        &self,
        salinan: &SesiLokal,
        percobaan: &PercobaanMasuk,
    ) -> Result<SesiPos, GagalMasukPos> {
        let gagal = salinan.setelah_gagal(percobaan.sekarang);
        self.sesi_lokal.simpan(&gagal).await?;
        Err(if gagal.is_terkunci(percobaan.sekarang) {
            GagalMasukPos::Terkunci
        } else {
            GagalMasukPos::KredensialSalah
        })
    }
}

#[cfg(test)]
#[path = "use_cases_tests.rs"]
mod tests;
