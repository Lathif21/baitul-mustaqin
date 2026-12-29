//! Pembaruan aplikasi pos dari server sendiri (OP-15, D-98). Pemeriksaan dan pemasangan lewat
//! updater Tauri ada di balik port, sehingga use case diuji tanpa jaringan.

use std::future::Future;

use serde::Serialize;

/// Rilis yang lebih baru dari aplikasi terpasang.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InfoPembaruan {
    pub versi: String,
    pub catatan: String,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GagalPembaruan {
    #[error("perangkat belum dipasang")]
    BelumDipasang,
    #[error("server tidak terjangkau")]
    TidakTerjangkau,
    /// Updater hanya mau mengunduh lewat https; server lokal `http://` tidak bisa memperbarui.
    #[error("alamat server bukan https")]
    BukanHttps,
    /// Installer tidak ditandatangani kunci updater pengurus, atau kunci publik belum diisi.
    #[error("tanda tangan installer tidak sah")]
    TandaTanganTidakSah,
    #[error("tidak ada pembaruan untuk dipasang")]
    TidakAdaPembaruan,
    #[error("pembaruan gagal: {0}")]
    Gagal(String),
}

impl GagalPembaruan {
    /// Kode stabil untuk tampilan.
    pub fn kode(&self) -> &'static str {
        match self {
            Self::BelumDipasang => "belum_dipasang",
            Self::TidakTerjangkau => "server_tidak_terjangkau",
            Self::BukanHttps => "pembaruan_butuh_https",
            Self::TandaTanganTidakSah => "tanda_tangan_tidak_sah",
            Self::TidakAdaPembaruan => "tidak_ada_pembaruan",
            Self::Gagal(_) => "pembaruan_gagal",
        }
    }
}

pub trait SumberPembaruan {
    fn periksa(&self)
    -> impl Future<Output = Result<Option<InfoPembaruan>, GagalPembaruan>> + Send;

    /// Mengunduh, memeriksa tanda tangan, lalu menjalankan installer. Di Windows aplikasi
    /// ditutup oleh installer dan dibuka lagi sesudahnya.
    fn pasang(&self) -> impl Future<Output = Result<(), GagalPembaruan>> + Send;
}

/// Sinkron sekali sebelum memasang, agar antrean sudah terkirim saat aplikasi ditutup. Gagal
/// sinkron tidak menghalangi pemasangan: antrean tetap aman di SQLite.
pub trait Penyinkron {
    fn sinkronkan(&self) -> impl Future<Output = ()> + Send;
}
