use std::future::Future;
use std::time::{Duration, SystemTime};

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

/// Gagal login beruntun yang membuat akun terkunci (OP-08).
pub const BATAS_GAGAL_LOGIN: u32 = 5;
/// Lama akun terkunci setelah mencapai batas gagal (OP-08).
pub const LAMA_KUNCI: Duration = Duration::from_secs(15 * 60);

/// Username akun: tanpa spasi, disimpan dalam huruf kecil agar login tidak peka huruf besar.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Username(String);

#[derive(Debug, thiserror::Error)]
#[error("username tidak valid")]
pub struct UsernameTidakValid;

impl KodeKesalahan for UsernameTidakValid {
    fn kode(&self) -> &'static str {
        "username_tidak_valid"
    }
}

impl Username {
    pub fn dari(teks: &str) -> Result<Self, UsernameTidakValid> {
        let bersih = teks.trim().to_lowercase();
        if bersih.is_empty() || bersih.contains(char::is_whitespace) {
            return Err(UsernameTidakValid);
        }
        Ok(Self(bersih))
    }

    pub fn nilai(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Admin,
    Dpd,
}

impl Role {
    pub fn nama(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Dpd => "dpd",
        }
    }
}

/// Hitungan gagal login dan masa kunci satu username (OP-08). Berlaku juga untuk username yang
/// tidak ada, agar pesan kunci tidak membocorkan akun mana yang ada.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusKunci {
    gagal: u32,
    terkunci_sampai: Option<SystemTime>,
}

impl StatusKunci {
    pub fn baru(gagal: u32, terkunci_sampai: Option<SystemTime>) -> Self {
        Self {
            gagal,
            terkunci_sampai,
        }
    }

    pub fn gagal(self) -> u32 {
        self.gagal
    }

    pub fn terkunci_sampai(self) -> Option<SystemTime> {
        self.terkunci_sampai
    }

    pub fn is_terkunci(self, sekarang: SystemTime) -> bool {
        self.terkunci_sampai.is_some_and(|sampai| sekarang < sampai)
    }

    /// Gagal ke-5 mengunci selama 15 menit; hitungan mulai lagi dari nol setelah kunci berakhir.
    pub fn setelah_gagal(self, sekarang: SystemTime) -> Self {
        let gagal = self.gagal + 1;
        if gagal >= BATAS_GAGAL_LOGIN {
            return Self::baru(0, Some(sekarang + LAMA_KUNCI));
        }
        Self::baru(gagal, None)
    }
}

/// Akun yang password-nya cocok; hanya akun aktif yang boleh masuk (AUTH-02).
pub trait AkunMasuk {
    fn is_aktif(&self) -> bool;
}

/// Port pemeriksa username dan password. Adaptornya memegang password dari formulir, sehingga
/// password tidak pernah melewati use case.
pub trait PemeriksaKredensial {
    type Akun: AkunMasuk + Send;

    fn periksa(
        &self,
        username: &Username,
    ) -> impl Future<Output = Result<Option<Self::Akun>, GalatPenyimpanan>> + Send;
}

/// Port penyimpanan status kunci per username.
pub trait RepositoriKunci {
    fn baca(
        &self,
        username: &Username,
    ) -> impl Future<Output = Result<StatusKunci, GalatPenyimpanan>> + Send;

    fn simpan(
        &self,
        username: &Username,
        status: StatusKunci,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Data akun baru; password dibuat dan di-hash oleh adaptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AkunBaru {
    pub username: Username,
    pub nama_tampilan: String,
    pub role: Role,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanPengguna {
    #[error("username sudah dipakai")]
    UsernameSudahAda,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Port penyimpanan akun.
pub trait RepositoriPengguna {
    /// Menolak username yang sudah dipakai walau ada dua permintaan bersamaan.
    fn buat(
        &self,
        akun: &AkunBaru,
        password: &str,
    ) -> impl Future<Output = Result<(), GagalSimpanPengguna>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pukul(detik: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
    }

    fn gagal_berulang(kali: u32, sekarang: SystemTime) -> StatusKunci {
        (0..kali).fold(StatusKunci::default(), |status, _| {
            status.setelah_gagal(sekarang)
        })
    }

    #[test]
    fn auth_01_menyimpan_username_dalam_huruf_kecil_tanpa_spasi_tepi() {
        let username = Username::dari("  Admin.Pusat ").unwrap();

        assert_eq!(username.nilai(), "admin.pusat");
    }

    #[test]
    fn auth_01_menolak_username_kosong_atau_berspasi() {
        assert!(Username::dari("   ").is_err());
        assert!(Username::dari("admin pusat").is_err());
    }

    #[test]
    fn auth_01_belum_terkunci_setelah_empat_kali_gagal() {
        let status = gagal_berulang(4, pukul(0));

        assert!(!status.is_terkunci(pukul(0)));
        assert_eq!(status.gagal(), 4);
    }

    #[test]
    fn auth_01_terkunci_lima_belas_menit_setelah_lima_kali_gagal() {
        let status = gagal_berulang(5, pukul(0));

        assert!(status.is_terkunci(pukul(15 * 60 - 1)));
        assert!(!status.is_terkunci(pukul(15 * 60)));
    }

    #[test]
    fn auth_01_menghitung_ulang_dari_nol_setelah_kunci_berakhir() {
        let status = gagal_berulang(5, pukul(0)).setelah_gagal(pukul(15 * 60));

        assert!(!status.is_terkunci(pukul(15 * 60)));
        assert_eq!(status.gagal(), 1);
    }
}
