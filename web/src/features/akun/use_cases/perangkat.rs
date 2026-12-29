//! Admin mendaftarkan perangkat pos, mencabut tokennya, atau membuat token baru (AUTH-05, D-76);
//! API pos mengenali perangkat dari tokennya.

use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::{
    HashToken, PembuatToken, PerangkatPos, RepositoriPerangkat, RingkasanPerangkat, TokenPerangkat,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

#[derive(Debug, thiserror::Error)]
pub enum GagalKelolaPerangkat {
    #[error("perangkat tidak ditemukan")]
    TidakDitemukan,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalKelolaPerangkat {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "perangkat_tidak_ditemukan",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Perangkat baru dengan tokennya; token hanya ada di sini untuk ditampilkan sekali.
#[derive(Debug)]
pub struct PerangkatTerdaftar {
    pub id: String,
    pub token: TokenPerangkat,
}

pub struct LihatPerangkat<R> {
    perangkat: R,
}

impl<R: RepositoriPerangkat> LihatPerangkat<R> {
    pub fn new(perangkat: R) -> Self {
        Self { perangkat }
    }

    pub async fn daftar(&self) -> Result<Vec<RingkasanPerangkat>, GalatPenyimpanan> {
        self.perangkat.daftar().await
    }

    pub async fn temukan(&self, id: &str) -> Result<RingkasanPerangkat, GagalKelolaPerangkat> {
        let perangkat = self.perangkat.temukan(id).await?;
        perangkat.ok_or(GagalKelolaPerangkat::TidakDitemukan)
    }
}

pub struct PortKelolaPerangkat<R, T, L> {
    pub perangkat: R,
    pub pembuat_token: T,
    pub log: L,
}

/// Setiap perubahan dicatat di log atas nama Admin di `konteks`, dengan ID perangkat saja.
pub struct KelolaPerangkat<R, T, L> {
    port: PortKelolaPerangkat<R, T, L>,
    konteks: KonteksAksi,
}

impl<R, T, L> KelolaPerangkat<R, T, L>
where
    R: RepositoriPerangkat,
    T: PembuatToken,
    L: PencatatAktivitas,
{
    pub fn new(port: PortKelolaPerangkat<R, T, L>, konteks: KonteksAksi) -> Self {
        Self { port, konteks }
    }

    pub async fn daftarkan(&self, nama: &str) -> Result<PerangkatTerdaftar, GagalKelolaPerangkat> {
        let token = self.port.pembuat_token.buat();
        let id = self.port.perangkat.daftarkan(nama, &token.hash()).await?;
        self.catat(Aksi::PerangkatDidaftarkan, &id).await?;
        Ok(PerangkatTerdaftar { id, token })
    }

    /// Perangkat dengan token dicabut berhenti sinkron sampai Admin membuat token baru.
    pub async fn cabut_token(&self, id: &str) -> Result<(), GagalKelolaPerangkat> {
        let ada = self
            .port
            .perangkat
            .cabut_token(id, self.konteks.waktu)
            .await?;
        if !ada {
            return Err(GagalKelolaPerangkat::TidakDitemukan);
        }
        self.catat(Aksi::TokenPerangkatDicabut, id).await
    }

    /// Token lama tidak berlaku lagi begitu token baru dibuat.
    pub async fn buat_token_baru(&self, id: &str) -> Result<TokenPerangkat, GagalKelolaPerangkat> {
        let token = self.port.pembuat_token.buat();
        let ada = self.port.perangkat.ganti_token(id, &token.hash()).await?;
        if !ada {
            return Err(GagalKelolaPerangkat::TidakDitemukan);
        }
        self.catat(Aksi::TokenPerangkatDibuat, id).await?;
        Ok(token)
    }

    async fn catat(&self, aksi: Aksi, id: &str) -> Result<(), GagalKelolaPerangkat> {
        let entri = EntriLog::baru(&self.konteks, aksi, Some(Entitas::perangkat(id)));
        Ok(self.port.log.catat(&entri).await?)
    }
}

/// API pos mengenali perangkat dari token `Bearer` dan mencatat waktu sinkron terakhirnya.
pub struct KenaliPerangkat<R> {
    perangkat: R,
}

impl<R: RepositoriPerangkat> KenaliPerangkat<R> {
    pub fn new(perangkat: R) -> Self {
        Self { perangkat }
    }

    /// `None` bila token tidak dikenal atau sudah dicabut.
    pub async fn jalankan(
        &self,
        token: &str,
        sekarang: SystemTime,
    ) -> Result<Option<PerangkatPos>, GalatPenyimpanan> {
        let Some(perangkat) = self.perangkat.kenali(&HashToken::dari_token(token)).await? else {
            return Ok(None);
        };
        self.perangkat
            .catat_sinkron(&perangkat.id, sekarang)
            .await?;
        Ok(Some(perangkat))
    }
}

#[cfg(test)]
#[path = "perangkat_tests.rs"]
mod tests;
