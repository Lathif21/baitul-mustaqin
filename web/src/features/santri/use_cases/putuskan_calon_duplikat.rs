//! Daftar dan keputusan calon duplikat (SAN-07, OP-10, D-72). Daftar untuk Admin dan DPD dalam
//! cakupannya; keputusan hanya oleh Admin (rute pusat), dicatat di log bersama perubahannya.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::santri::domain::{
    CalonDuplikat, Dipertahankan, Penggabungan, RepositoriCalonDuplikat,
};

#[derive(Debug, thiserror::Error)]
pub enum GagalPutuskanDuplikat {
    /// Tidak ada, di luar cakupan, atau sudah diputuskan lebih dulu.
    #[error("calon duplikat tidak ditemukan atau sudah diputuskan")]
    TidakDitemukan,
    #[error("keputusan calon duplikat butuh pengguna yang login")]
    TanpaPengguna,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalPutuskanDuplikat {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "calon_duplikat_tidak_ditemukan",
            Self::TanpaPengguna => "tanpa_pengguna",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Pasangan terbuka dalam cakupan pengguna.
pub struct LihatCalonDuplikat<R> {
    calon: R,
}

impl<R: RepositoriCalonDuplikat> LihatCalonDuplikat<R> {
    pub fn new(calon: R) -> Self {
        Self { calon }
    }

    pub async fn daftar(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<CalonDuplikat>, GalatPenyimpanan> {
        self.calon.daftar_terbuka(cakupan).await
    }

    /// `None` bila tidak ada, di luar cakupan, atau sudah diputuskan; handler menjawab 404.
    pub async fn satu(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<CalonDuplikat>, GalatPenyimpanan> {
        self.calon.terbuka(id, cakupan).await
    }
}

/// Pilihan Admin untuk satu pasangan.
pub struct KeputusanGabung {
    pub calon_id: String,
    pub dipertahankan: Dipertahankan,
}

/// Dijalankan di dalam satu transaksi database bersama lognya.
pub struct PutuskanCalonDuplikat<R, L> {
    calon: R,
    log: L,
}

impl<R: RepositoriCalonDuplikat, L: PencatatAktivitas> PutuskanCalonDuplikat<R, L> {
    pub fn new(calon: R, log: L) -> Self {
        Self { calon, log }
    }

    /// Santri lain dihapus lunak; nomor santrinya tidak dipakai ulang (OP-10).
    pub async fn gabungkan(
        &self,
        keputusan: &KeputusanGabung,
        konteks: &KonteksAksi,
    ) -> Result<Penggabungan, GagalPutuskanDuplikat> {
        let oleh = pelaku(konteks)?;
        let calon = self.pasangan_terbuka(&keputusan.calon_id).await?;
        let gabungan = calon.gabungan(keputusan.dipertahankan);
        if !self.calon.gabungkan(&gabungan, oleh).await? {
            return Err(GagalPutuskanDuplikat::TidakDitemukan);
        }
        let entitas = Some(Entitas::santri(&gabungan.dipertahankan_id));
        let entri = EntriLog::baru(konteks, Aksi::SantriDigabung, entitas)
            .dengan_alasan(&gabungan.dihapus_id);
        self.log.catat(&entri).await?;
        Ok(gabungan)
    }

    /// Pasangan itu tidak muncul lagi di daftar.
    pub async fn tolak(
        &self,
        calon_id: &str,
        konteks: &KonteksAksi,
    ) -> Result<(), GagalPutuskanDuplikat> {
        let oleh = pelaku(konteks)?;
        if !self.calon.tandai_bukan_duplikat(calon_id, oleh).await? {
            return Err(GagalPutuskanDuplikat::TidakDitemukan);
        }
        let entitas = Some(Entitas::calon_duplikat(calon_id));
        let entri = EntriLog::baru(konteks, Aksi::CalonDuplikatDitolak, entitas);
        Ok(self.log.catat(&entri).await?)
    }

    async fn pasangan_terbuka(&self, id: &str) -> Result<CalonDuplikat, GagalPutuskanDuplikat> {
        let calon = self.calon.terbuka(id, &CakupanWilayah::Semua).await?;
        calon.ok_or(GagalPutuskanDuplikat::TidakDitemukan)
    }
}

fn pelaku(konteks: &KonteksAksi) -> Result<&str, GagalPutuskanDuplikat> {
    konteks
        .pengguna_id
        .as_deref()
        .ok_or(GagalPutuskanDuplikat::TanpaPengguna)
}

#[cfg(test)]
#[path = "putuskan_calon_duplikat_tests.rs"]
mod tests;
