use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

use super::Username;

/// Panjang minimal password yang dibuat atau direset Admin (OP-08, D-54).
pub const PANJANG_MIN_PASSWORD: usize = 10;

/// Password baru yang diketik Admin; panjangnya diperiksa saat dibuat.
pub struct PasswordBaru(String);

#[derive(Debug, thiserror::Error)]
#[error("password terlalu pendek")]
pub struct PasswordTerlaluPendek;

impl KodeKesalahan for PasswordTerlaluPendek {
    fn kode(&self) -> &'static str {
        "password_terlalu_pendek"
    }
}

impl PasswordBaru {
    pub fn dari(teks: &str) -> Result<Self, PasswordTerlaluPendek> {
        if teks.chars().count() < PANJANG_MIN_PASSWORD {
            return Err(PasswordTerlaluPendek);
        }
        Ok(Self(teks.to_owned()))
    }

    pub fn nilai(&self) -> &str {
        &self.0
    }
}

/// Akun DPD selalu terhubung ke tepat satu DPD (AUTH-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    Admin,
    Dpd { dpd_id: String },
}

impl Role {
    pub fn nama(&self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Dpd { .. } => "dpd",
        }
    }

    pub fn dpd_id(&self) -> Option<&str> {
        match self {
            Self::Admin => None,
            Self::Dpd { dpd_id } => Some(dpd_id),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AkunBaru {
    pub username: Username,
    pub nama_tampilan: String,
    pub role: Role,
}

/// Baris daftar akun untuk halaman Kelola akun.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanAkun {
    pub id: String,
    pub username: String,
    pub nama_tampilan: String,
    pub role: String,
    pub nama_dpd: Option<String>,
    pub aktif: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanPengguna {
    #[error("username sudah dipakai")]
    UsernameSudahAda,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

#[derive(Debug, thiserror::Error)]
pub enum GagalUbahAkun {
    #[error("akun tidak ditemukan")]
    TidakDitemukan,
    #[error("Admin aktif terakhir tidak bisa dinonaktifkan")]
    AdminAktifTerakhir,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Port penyimpanan akun. `id` adalah UUID akun dalam bentuk teks.
pub trait RepositoriPengguna {
    /// Mengembalikan ID akun baru. Menolak username yang sudah dipakai walau ada dua permintaan
    /// bersamaan.
    fn buat(
        &self,
        akun: &AkunBaru,
        password: &PasswordBaru,
    ) -> impl Future<Output = Result<String, GagalSimpanPengguna>> + Send;

    fn temukan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<RingkasanAkun>, GalatPenyimpanan>> + Send;

    fn daftar(&self) -> impl Future<Output = Result<Vec<RingkasanAkun>, GalatPenyimpanan>> + Send;

    /// Menolak menonaktifkan Admin aktif terakhir, juga bila dua Admin saling menonaktifkan
    /// bersamaan.
    fn nonaktifkan(&self, id: &str) -> impl Future<Output = Result<(), GagalUbahAkun>> + Send;

    fn aktifkan(&self, id: &str) -> impl Future<Output = Result<(), GagalUbahAkun>> + Send;

    /// Mengganti password dan membuka kunci akun (OP-08).
    fn ganti_password(
        &self,
        id: &str,
        password: &PasswordBaru,
    ) -> impl Future<Output = Result<(), GagalUbahAkun>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_02_menerima_password_minimal_10_karakter() {
        assert!(PasswordBaru::dari("123456789").is_err());
        assert!(PasswordBaru::dari("1234567890").is_ok());
    }

    #[test]
    fn auth_02_akun_dpd_membawa_dpd_dan_admin_tidak() {
        let dpd = Role::Dpd {
            dpd_id: "dpd-1".to_owned(),
        };

        assert_eq!((dpd.nama(), dpd.dpd_id()), ("dpd", Some("dpd-1")));
        assert_eq!((Role::Admin.nama(), Role::Admin.dpd_id()), ("admin", None));
    }
}
