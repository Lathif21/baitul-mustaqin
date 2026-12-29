//! Jeda minimal 1 bulan setelah scan keluar (D-03, OP-02), dihitung per tanggal WIB.

use std::fmt;

use jiff::civil::Date;
use jiff::{Timestamp, ToSpan};

use crate::wib::tanggal_wib;

/// Scan masuk sebelum tanggal `boleh_masuk` ditolak dan tidak bisa dilewati (D-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JedaBelumTerpenuhi {
    pub boleh_masuk: Date,
}

impl JedaBelumTerpenuhi {
    pub fn kode(&self) -> &'static str {
        "jeda_belum_terpenuhi"
    }
}

impl fmt::Display for JedaBelumTerpenuhi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "jeda belum terpenuhi sampai {}", self.boleh_masuk)
    }
}

impl std::error::Error for JedaBelumTerpenuhi {}

/// Tanggal yang sama bulan berikutnya; bila tidak ada, akhir bulan itu (31 Jan → 28/29 Feb).
pub fn tanggal_boleh_masuk(keluar: Date) -> Date {
    keluar.saturating_add(1.month())
}

/// Santri yang belum pernah keluar tidak terikat jeda.
pub fn periksa_jeda(
    keluar_terakhir: Option<Timestamp>,
    waktu_scan: Timestamp,
) -> Result<(), JedaBelumTerpenuhi> {
    let Some(keluar) = keluar_terakhir else {
        return Ok(());
    };
    let boleh_masuk = tanggal_boleh_masuk(tanggal_wib(keluar));
    if tanggal_wib(waktu_scan) < boleh_masuk {
        return Err(JedaBelumTerpenuhi { boleh_masuk });
    }
    Ok(())
}
