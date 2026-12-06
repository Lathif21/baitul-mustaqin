use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::{
    GagalUbahAkun, PasswordBaru, RepositoriPengguna, RingkasanAkun,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

#[derive(Debug, thiserror::Error)]
pub enum GagalKelolaAkun {
    #[error("akun tidak ditemukan")]
    TidakDitemukan,
    #[error("Admin tidak bisa menonaktifkan akunnya sendiri")]
    NonaktifkanDiriSendiri,
    #[error("Admin aktif terakhir tidak bisa dinonaktifkan")]
    AdminAktifTerakhir,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalKelolaAkun {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "akun_tidak_ditemukan",
            Self::NonaktifkanDiriSendiri => "nonaktifkan_diri_sendiri",
            Self::AdminAktifTerakhir => "admin_aktif_terakhir",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalUbahAkun> for GagalKelolaAkun {
    fn from(galat: GagalUbahAkun) -> Self {
        match galat {
            GagalUbahAkun::TidakDitemukan => Self::TidakDitemukan,
            GagalUbahAkun::AdminAktifTerakhir => Self::AdminAktifTerakhir,
            GagalUbahAkun::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Admin melihat daftar dan rincian akun (AUTH-02).
pub struct KelolaAkun<P> {
    pengguna: P,
}

impl<P: RepositoriPengguna> KelolaAkun<P> {
    pub fn new(pengguna: P) -> Self {
        Self { pengguna }
    }

    pub async fn temukan(&self, id: &str) -> Result<RingkasanAkun, GagalKelolaAkun> {
        let akun = self.pengguna.temukan(id).await?;
        akun.ok_or(GagalKelolaAkun::TidakDitemukan)
    }

    pub async fn daftar(&self) -> Result<Vec<RingkasanAkun>, GalatPenyimpanan> {
        self.pengguna.daftar().await
    }
}

/// Admin menonaktifkan, mengaktifkan, dan mereset password akun (AUTH-02); setiap perubahan
/// dicatat di log atas nama Admin di `konteks` (LOG-01). Setelah reset, pengguna tidak wajib
/// mengganti password (D-51).
pub struct UbahAkun<P, L> {
    pengguna: P,
    log: L,
    konteks: KonteksAksi,
}

impl<P: RepositoriPengguna, L: PencatatAktivitas> UbahAkun<P, L> {
    pub fn new(pengguna: P, log: L, konteks: KonteksAksi) -> Self {
        Self {
            pengguna,
            log,
            konteks,
        }
    }

    pub async fn nonaktifkan(&self, id: &str) -> Result<(), GagalKelolaAkun> {
        if self.konteks.pengguna_id.as_deref() == Some(id) {
            return Err(GagalKelolaAkun::NonaktifkanDiriSendiri);
        }
        self.pengguna.nonaktifkan(id).await?;
        self.catat(Aksi::AkunDinonaktifkan, id).await
    }

    pub async fn aktifkan(&self, id: &str) -> Result<(), GagalKelolaAkun> {
        self.pengguna.aktifkan(id).await?;
        self.catat(Aksi::AkunDiaktifkan, id).await
    }

    pub async fn reset_password(
        &self,
        id: &str,
        password: &PasswordBaru,
    ) -> Result<(), GagalKelolaAkun> {
        self.pengguna.ganti_password(id, password).await?;
        self.catat(Aksi::PasswordDireset, id).await
    }

    async fn catat(&self, aksi: Aksi, id: &str) -> Result<(), GagalKelolaAkun> {
        let entri = EntriLog::baru(&self.konteks, aksi, Some(Entitas::pengguna(id)));
        Ok(self.log.catat(&entri).await?)
    }
}

#[cfg(test)]
#[path = "kelola_akun_tests.rs"]
mod tests;
