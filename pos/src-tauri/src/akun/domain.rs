//! Login aplikasi pos (AUTH-06, OP-13, D-93): sesi pos, salinan verifikasi untuk login offline,
//! dan port yang dipakai use case. Waktu selalu datang sebagai argumen.

use std::fmt;
use std::future::Future;

use jiff::{SignedDuration, Timestamp};

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Sesi pos berlaku 12 jam, sama dengan sesi web (OP-08).
pub const LAMA_SESI: SignedDuration = SignedDuration::from_hours(12);
/// Login offline hanya untuk akun yang login online di perangkat ini dalam 7 hari terakhir.
pub const BERLAKU_OFFLINE: SignedDuration = SignedDuration::from_hours(7 * 24);
pub const BATAS_GAGAL: u32 = 5;
pub const LAMA_KUNCI: SignedDuration = SignedDuration::from_mins(15);

/// Password yang diketik; isinya tidak pernah tampil di Debug atau log (PRIV-01).
pub struct Password(pub String);

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password([disembunyikan])")
    }
}

/// Satu percobaan login: username sudah dirapikan, password, dan waktu percobaan.
#[derive(Debug)]
pub struct PercobaanMasuk {
    pub username: String,
    pub password: Password,
    pub sekarang: Timestamp,
}

impl PercobaanMasuk {
    pub fn baru(username: &str, password: String, sekarang: Timestamp) -> Self {
        Self {
            username: rapikan_username(username),
            password: Password(password),
            sekarang,
        }
    }

    /// Salinan verifikasi offline setelah login online berhasil: berlaku 7 hari (OP-13).
    pub fn salinan_offline(&self, admin: &AdminServer, hash: String) -> SesiLokal {
        SesiLokal {
            pengguna_id: admin.pengguna_id.clone(),
            username: self.username.clone(),
            nama_tampilan: admin.nama_tampilan.clone(),
            hash,
            berlaku_sampai: self.sekarang + BERLAKU_OFFLINE,
            gagal: 0,
            terkunci_sampai: None,
        }
    }
}

/// Username tanpa spasi di tepi dan tanpa membedakan huruf besar (D-53).
pub fn rapikan_username(username: &str) -> String {
    username.trim().to_lowercase()
}

/// Admin yang sedang memakai pos; ID-nya dibawa setiap aksi perangkat (AUTH-06).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SesiPos {
    pub pengguna_id: String,
    pub nama_tampilan: String,
    pub berakhir_at: Timestamp,
    pub is_offline: bool,
}

impl SesiPos {
    pub fn is_berlaku(&self, sekarang: Timestamp) -> bool {
        sekarang < self.berakhir_at
    }
}

/// Salinan verifikasi login offline per akun (tabel `sesi_lokal`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SesiLokal {
    pub pengguna_id: String,
    pub username: String,
    pub nama_tampilan: String,
    pub hash: String,
    pub berlaku_sampai: Timestamp,
    pub gagal: u32,
    pub terkunci_sampai: Option<Timestamp>,
}

impl SesiLokal {
    pub fn is_terkunci(&self, sekarang: Timestamp) -> bool {
        self.terkunci_sampai.is_some_and(|sampai| sekarang < sampai)
    }

    /// Kegagalan ke-5 mengunci 15 menit lalu menghitung ulang dari nol (OP-08).
    pub fn setelah_gagal(&self, sekarang: Timestamp) -> Self {
        let gagal = self.gagal + 1;
        let terkunci = gagal >= BATAS_GAGAL;
        Self {
            gagal: if terkunci { 0 } else { gagal },
            terkunci_sampai: terkunci.then(|| sekarang + LAMA_KUNCI),
            ..self.clone()
        }
    }

    pub fn setelah_berhasil(&self) -> Self {
        Self {
            gagal: 0,
            terkunci_sampai: None,
            ..self.clone()
        }
    }

    pub fn sesi(&self, sekarang: Timestamp) -> SesiPos {
        SesiPos {
            pengguna_id: self.pengguna_id.clone(),
            nama_tampilan: self.nama_tampilan.clone(),
            berakhir_at: sekarang + LAMA_SESI,
            is_offline: true,
        }
    }
}

/// Admin yang diterima server lewat `POST /api/pos/masuk`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminServer {
    pub pengguna_id: String,
    pub nama_tampilan: String,
}

impl AdminServer {
    pub fn sesi_online(self, sekarang: Timestamp) -> SesiPos {
        SesiPos {
            pengguna_id: self.pengguna_id,
            nama_tampilan: self.nama_tampilan,
            berakhir_at: sekarang + LAMA_SESI,
            is_offline: false,
        }
    }
}

/// Jawaban server yang bukan penerimaan.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PenolakanServer {
    #[error("username atau password salah")]
    KredensialSalah,
    #[error("terlalu banyak percobaan gagal")]
    Terkunci,
    /// Jaringan putus atau server tidak menjawab: pos mencoba login offline.
    #[error("server tidak terjangkau")]
    TidakTerjangkau,
    #[error("server menolak: {0}")]
    Lain(String),
}

#[derive(Debug, thiserror::Error)]
pub enum GagalMasukPos {
    #[error("username atau password salah")]
    KredensialSalah,
    #[error("terlalu banyak percobaan gagal")]
    Terkunci,
    #[error("akun belum pernah login online di perangkat ini dalam 7 hari terakhir")]
    BelumBisaOffline,
    #[error("server menolak: {0}")]
    Server(String),
    #[error("hash login offline gagal dibuat")]
    Hash,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl GagalMasukPos {
    pub fn kode(&self) -> &'static str {
        match self {
            Self::KredensialSalah => "kredensial_salah",
            Self::Terkunci => "akun_terkunci",
            Self::BelumBisaOffline => "login_offline_tidak_tersedia",
            Self::Server(_) => "server_menolak",
            Self::Hash => "hash_gagal",
            Self::Penyimpanan(_) => "database_lokal_gagal",
        }
    }
}

pub trait ServerMasuk {
    fn masuk(
        &self,
        username: &str,
        password: &Password,
    ) -> impl Future<Output = Result<AdminServer, PenolakanServer>> + Send;
}

pub trait RepositoriSesiLokal {
    fn baca(
        &self,
        username: &str,
    ) -> impl Future<Output = Result<Option<SesiLokal>, GalatPenyimpanan>> + Send;

    fn simpan(&self, sesi: &SesiLokal)
    -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Menghapus salinan yang sudah tidak bisa dipakai login offline (retensi data pribadi).
    fn hapus_kedaluwarsa(
        &self,
        sekarang: Timestamp,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Hash satu arah untuk login offline (argon2id di infrastruktur).
pub trait PembuatHash {
    fn buat(&self, password: &Password) -> Option<String>;

    fn cocok(&self, password: &Password, hash: &str) -> bool;
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
