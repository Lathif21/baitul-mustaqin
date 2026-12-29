//! Satu putaran sinkron (OFF-02, OFF-03, PRIV-06): kirim antrean berurutan, tarik ulang santri
//! yang aksinya ditolak, tarik perubahan semua tabel, lalu rapikan foto.

use std::collections::HashSet;

use jiff::Timestamp;

use crate::sinkron::domain::{
    AksiAntre, BATAS_FOTO, BATAS_KIRIMAN, GagalSinkron, HasilAksi, HasilKirim, TabelTarik,
    santri_aksi,
};
use crate::sinkron::port::{
    FolderFoto, PenyimpananAntrean, PenyimpananCatatanFoto, PenyimpananPengaturan,
    PenyimpananSalinan, ServerSinkron,
};

use super::tarik_santri::ganti_dari_server;

/// Penyimpanan lokal yang dipakai satu putaran sinkron.
pub trait PenyimpananPutaran:
    PenyimpananAntrean + PenyimpananSalinan + PenyimpananCatatanFoto + PenyimpananPengaturan + Sync
{
}

impl<T> PenyimpananPutaran for T where
    T: PenyimpananAntrean
        + PenyimpananSalinan
        + PenyimpananCatatanFoto
        + PenyimpananPengaturan
        + Sync
{
}

#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RingkasanSinkron {
    pub diterima: u32,
    pub ditolak: u32,
}

pub struct Sinkronkan<'a, S, L, F> {
    server: &'a S,
    lokal: &'a L,
    folder: &'a F,
}

impl<'a, S, L, F> Sinkronkan<'a, S, L, F>
where
    S: ServerSinkron + Sync,
    L: PenyimpananPutaran,
    F: FolderFoto + Sync,
{
    pub fn new(server: &'a S, lokal: &'a L, folder: &'a F) -> Self {
        Self {
            server,
            lokal,
            folder,
        }
    }

    pub async fn jalankan(&self, sekarang: Timestamp) -> Result<RingkasanSinkron, GagalSinkron> {
        let (ringkasan, santri_ditolak) = self.kirim_antrean(sekarang).await?;
        for santri_id in santri_ditolak {
            ganti_dari_server(self.server, self.lokal, &santri_id).await?;
        }
        self.tarik_semua().await?;
        self.rapikan_foto().await?;
        self.lokal.catat_sinkron(sekarang).await?;
        Ok(ringkasan)
    }

    /// Berhenti bila jaringan gagal; aksi yang ditolak aturan tidak menahan antrean (OFF-02).
    async fn kirim_antrean(
        &self,
        sekarang: Timestamp,
    ) -> Result<(RingkasanSinkron, Vec<String>), GagalSinkron> {
        let mut ringkasan = RingkasanSinkron::default();
        let mut santri_ditolak = Vec::new();
        loop {
            let kiriman = self.lokal.antrean(BATAS_KIRIMAN).await?;
            if kiriman.is_empty() {
                return Ok((ringkasan, santri_ditolak));
            }
            let hasil = self.server.kirim(&kiriman).await?;
            self.lokal.selesaikan(&hasil, sekarang).await?;
            for aksi in ditolak(&kiriman, &hasil) {
                santri_ditolak.extend(self.santri_terdampak(aksi).await?);
            }
            hitung(&mut ringkasan, &hasil);
            if hasil.len() < kiriman.len() {
                return Ok((ringkasan, santri_ditolak));
            }
        }
    }

    async fn santri_terdampak(&self, aksi: &AksiAntre) -> Result<Option<String>, GagalSinkron> {
        if let Some(santri_id) = aksi.santri_id.as_deref().or_else(|| santri_aksi(&aksi.isi)) {
            return Ok(Some(santri_id.to_owned()));
        }
        let Some(kedatangan_id) = aksi.isi["kedatangan_id"].as_str() else {
            return Ok(None);
        };
        Ok(self.lokal.santri_kedatangan(kedatangan_id).await?)
    }

    async fn tarik_semua(&self) -> Result<(), GagalSinkron> {
        for tabel in TabelTarik::URUTAN {
            self.tarik_tabel(tabel).await?;
        }
        Ok(())
    }

    async fn tarik_tabel(&self, tabel: TabelTarik) -> Result<(), GagalSinkron> {
        loop {
            let cursor = self.lokal.cursor(tabel).await?;
            let halaman = self.server.tarik(tabel, cursor.as_deref()).await?;
            self.lokal.terapkan(tabel, &halaman).await?;
            if halaman.is_selesai || halaman.cursor.is_none() || halaman.cursor == cursor {
                return Ok(());
            }
        }
    }

    /// PRIV-06: foto yang tidak lagi dibutuhkan dihapus lebih dulu, lalu foto baru diunduh.
    async fn rapikan_foto(&self) -> Result<(), GagalSinkron> {
        let perlu: HashSet<String> = self.lokal.santri_perlu_foto().await?.into_iter().collect();
        let ada: HashSet<String> = self.folder.daftar()?.into_iter().collect();
        for santri_id in ada.difference(&perlu) {
            self.folder.hapus(santri_id)?;
            self.lokal.hapus_catatan_foto(santri_id).await?;
        }
        for santri_id in perlu.difference(&ada).take(BATAS_FOTO) {
            if let Some(isi) = self.server.foto(santri_id).await? {
                let path = self.folder.tulis(santri_id, &isi)?;
                self.lokal.catat_foto(santri_id, &path).await?;
            }
        }
        Ok(())
    }
}

fn ditolak<'a>(kiriman: &'a [AksiAntre], hasil: &[HasilKirim]) -> Vec<&'a AksiAntre> {
    let is_ditolak = |aksi: &AksiAntre| {
        hasil
            .iter()
            .any(|satu| satu.id == aksi.id && matches!(satu.hasil, HasilAksi::Ditolak { .. }))
    };
    kiriman.iter().filter(|aksi| is_ditolak(aksi)).collect()
}

fn hitung(ringkasan: &mut RingkasanSinkron, hasil: &[HasilKirim]) {
    for satu in hasil {
        match satu.hasil {
            HasilAksi::Diterima => ringkasan.diterima += 1,
            HasilAksi::Ditolak { .. } => ringkasan.ditolak += 1,
        }
    }
}
