//! Bagian teknis yang dipakai semua fitur dan bukan konsep domain (D-45). Tanpa Laravel, agar
//! domain boleh memakainya.

mod tanggal;
mod waktu;

use std::error::Error;

pub use tanggal::{Tanggal, TanggalTidakValid};
pub use waktu::waktu_aturan;

/// Kesalahan dengan kode stabil, sama di server, aplikasi pos, dan kunci pesan Vue.
pub trait KodeKesalahan {
    fn kode(&self) -> &'static str;
}

/// Kegagalan penyimpanan yang dibawa melewati port domain tanpa memperlihatkan framework-nya.
#[derive(Debug, thiserror::Error)]
#[error("penyimpanan gagal")]
pub struct GalatPenyimpanan(#[source] Box<dyn Error + Send + Sync>);

impl GalatPenyimpanan {
    pub fn dari(galat: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self(galat.into())
    }
}

impl KodeKesalahan for GalatPenyimpanan {
    fn kode(&self) -> &'static str {
        "penyimpanan_gagal"
    }
}
