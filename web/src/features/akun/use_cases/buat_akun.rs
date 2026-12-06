use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::{
    AkunBaru, GagalSimpanPengguna, PasswordBaru, RepositoriPengguna, Role, Username,
};
use crate::features::dpd::domain::RepositoriDpd;
use crate::features::dpd::use_cases::{BuatDpd, GagalBuatDpd};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah};

/// Akun DPD dipilih lewat kab/kota-nya; DPD dibuat bila belum ada (D-54).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JenisAkun {
    Admin,
    Dpd { kode_kabkota: KodeWilayah },
}

pub struct DataAkunBaru {
    pub username: Username,
    pub nama_tampilan: String,
    pub jenis: JenisAkun,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalBuatAkun {
    #[error("nama tampilan kosong")]
    NamaTampilanKosong,
    #[error("username sudah dipakai")]
    UsernameSudahAda,
    #[error(transparent)]
    Dpd(GagalBuatDpd),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalBuatAkun {
    fn kode(&self) -> &'static str {
        match self {
            Self::NamaTampilanKosong => "nama_tampilan_kosong",
            Self::UsernameSudahAda => "username_sudah_ada",
            Self::Dpd(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalSimpanPengguna> for GagalBuatAkun {
    fn from(galat: GagalSimpanPengguna) -> Self {
        match galat {
            GagalSimpanPengguna::UsernameSudahAda => Self::UsernameSudahAda,
            GagalSimpanPengguna::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Admin membuat akun Admin atau DPD (AUTH-02); juga dipakai perintah Admin pertama (D-51).
pub struct BuatAkun<P, W, D> {
    pengguna: P,
    dpd: BuatDpd<W, D>,
}

impl<P: RepositoriPengguna, W: RepositoriWilayah, D: RepositoriDpd> BuatAkun<P, W, D> {
    pub fn new(pengguna: P, wilayah: W, dpd: D) -> Self {
        Self {
            pengguna,
            dpd: BuatDpd::new(wilayah, dpd),
        }
    }

    pub async fn jalankan(
        &self,
        data: &DataAkunBaru,
        password: &PasswordBaru,
    ) -> Result<(), GagalBuatAkun> {
        let nama_tampilan = data.nama_tampilan.trim();
        if nama_tampilan.is_empty() {
            return Err(GagalBuatAkun::NamaTampilanKosong);
        }
        let akun = AkunBaru {
            username: data.username.clone(),
            nama_tampilan: nama_tampilan.to_owned(),
            role: self.role_untuk(&data.jenis).await?,
        };
        Ok(self.pengguna.buat(&akun, password).await?)
    }

    async fn role_untuk(&self, jenis: &JenisAkun) -> Result<Role, GagalBuatAkun> {
        match jenis {
            JenisAkun::Admin => Ok(Role::Admin),
            JenisAkun::Dpd { kode_kabkota } => {
                let dpd = self.dpd.pastikan(kode_kabkota).await;
                let dpd = dpd.map_err(GagalBuatAkun::Dpd)?;
                Ok(Role::Dpd { dpd_id: dpd.id })
            }
        }
    }
}

#[cfg(test)]
#[path = "buat_akun_tests.rs"]
mod tests;
