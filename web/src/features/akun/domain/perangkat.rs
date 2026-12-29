//! Perangkat pos dan token sinkronnya (AUTH-05, D-76). Server hanya menyimpan hash SHA-256 token;
//! token asli ditampilkan sekali kepada Admin, lalu tidak disimpan di mana pun.

use std::fmt;
use std::future::Future;
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::bersama::GalatPenyimpanan;

/// Token asli. `Debug` tidak mencetak isinya, agar token tidak masuk log.
pub struct TokenPerangkat(String);

impl TokenPerangkat {
    pub fn dari(teks: String) -> Self {
        Self(teks)
    }

    pub fn teks(&self) -> &str {
        &self.0
    }

    pub fn hash(&self) -> HashToken {
        HashToken::dari_token(&self.0)
    }
}

impl fmt::Debug for TokenPerangkat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenPerangkat(..)")
    }
}

/// SHA-256 token dalam heksadesimal huruf kecil, seperti yang disimpan di `perangkat.token_hash`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashToken(String);

impl HashToken {
    pub fn dari_token(token: &str) -> Self {
        let digest = Sha256::digest(token.as_bytes());
        Self(digest.iter().map(|bita| format!("{bita:02x}")).collect())
    }

    pub fn teks(&self) -> &str {
        &self.0
    }
}

/// Perangkat yang dikenali dari tokennya, untuk permintaan API pos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PerangkatPos {
    pub id: String,
    pub nama: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanPerangkat {
    pub id: String,
    pub nama: String,
    pub terakhir_sinkron_at: Option<SystemTime>,
    pub token_dicabut_at: Option<SystemTime>,
}

/// Sumber token acak; adaptornya memakai pembangkit acak sistem operasi.
pub trait PembuatToken {
    fn buat(&self) -> TokenPerangkat;
}

pub trait RepositoriPerangkat {
    /// ID perangkat baru.
    fn daftarkan(
        &self,
        nama: &str,
        hash: &HashToken,
    ) -> impl Future<Output = Result<String, GalatPenyimpanan>> + Send;

    fn daftar(
        &self,
    ) -> impl Future<Output = Result<Vec<RingkasanPerangkat>, GalatPenyimpanan>> + Send;

    fn temukan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<RingkasanPerangkat>, GalatPenyimpanan>> + Send;

    /// `false` bila perangkat tidak ada. Token yang sudah dicabut tetap pada waktu cabut pertama.
    fn cabut_token(
        &self,
        id: &str,
        waktu: SystemTime,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;

    /// Mengganti hash dan mengaktifkan token lagi; `false` bila perangkat tidak ada.
    fn ganti_token(
        &self,
        id: &str,
        hash: &HashToken,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;

    /// Perangkat pemilik hash itu, hanya bila tokennya belum dicabut.
    fn kenali(
        &self,
        hash: &HashToken,
    ) -> impl Future<Output = Result<Option<PerangkatPos>, GalatPenyimpanan>> + Send;

    fn catat_sinkron(
        &self,
        id: &str,
        waktu: SystemTime,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    mod auth_05_token_perangkat {
        use super::*;

        #[test]
        fn hash_adalah_sha256_heksadesimal_huruf_kecil() {
            let hash = TokenPerangkat::dari("abc".to_owned()).hash();

            assert_eq!(
                hash.teks(),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            );
        }

        #[test]
        fn debug_tidak_mencetak_token() {
            let token = TokenPerangkat::dari("rahasia-sintetis".to_owned());

            assert!(!format!("{token:?}").contains("rahasia"));
        }
    }
}
