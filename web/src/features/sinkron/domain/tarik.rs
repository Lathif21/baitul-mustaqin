//! Tarik data untuk aplikasi pos (OFF-01, OFF-03, D-78). Setiap baris dikirim sebagai objek JSON
//! yang disusun adaptor dengan daftar kolom tetap, sehingga hanya data ringkas yang keluar.

use std::future::Future;
use std::time::{Duration, SystemTime};

use crate::bersama::GalatPenyimpanan;

use super::cursor::Cursor;

/// Baris per halaman tarik.
pub const BATAS_HALAMAN: u32 = 1000;

/// Baris yang baru berubah ditahan sebentar, agar transaksi lain yang mulai lebih awal tetapi
/// selesai lebih lambat tidak terlewat oleh cursor.
pub const JEDA_CURSOR: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabelTarik {
    Santri,
    Izin,
    Kamar,
    Loker,
    JenisBarang,
    JenisBarangAlias,
    Kedatangan,
    Penitipan,
}

impl TabelTarik {
    pub const SEMUA: [Self; 8] = [
        Self::Santri,
        Self::Izin,
        Self::Kamar,
        Self::Loker,
        Self::JenisBarang,
        Self::JenisBarangAlias,
        Self::Kedatangan,
        Self::Penitipan,
    ];

    pub fn nama(self) -> &'static str {
        match self {
            Self::Santri => "santri",
            Self::Izin => "izin",
            Self::Kamar => "kamar",
            Self::Loker => "loker",
            Self::JenisBarang => "jenis_barang",
            Self::JenisBarangAlias => "jenis_barang_alias",
            Self::Kedatangan => "kedatangan",
            Self::Penitipan => "penitipan",
        }
    }

    pub fn dari_nama(nama: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|tabel| tabel.nama() == nama)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermintaanTarik {
    pub tabel: TabelTarik,
    pub cursor: Option<Cursor>,
    /// Hanya baris dengan `updated_at` sebelum waktu ini.
    pub sebelum: SystemTime,
    pub batas: u32,
}

/// Satu baris: objek JSON siap kirim dan cursor sesudah baris itu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisTarik {
    pub json: String,
    pub cursor: Cursor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HalamanTarik {
    pub baris: Vec<String>,
    /// Cursor untuk permintaan berikutnya; sama dengan cursor permintaan bila halaman kosong.
    pub cursor: Option<Cursor>,
    pub is_selesai: bool,
}

/// Santri yang di-scan saat online, ditarik dulu sebelum pengecekan scan masuk (OFF-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SantriTunggal {
    pub santri: String,
    pub izin: Vec<String>,
    pub kedatangan: Vec<String>,
    pub penitipan: Vec<String>,
}

pub trait SumberTarik {
    fn halaman(
        &self,
        permintaan: &PermintaanTarik,
    ) -> impl Future<Output = Result<Vec<BarisTarik>, GalatPenyimpanan>> + Send;

    fn santri(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<SantriTunggal>, GalatPenyimpanan>> + Send;

    /// Path foto hanya untuk santri dengan izin aktif atau kedatangan aktif (PRIV-06).
    fn foto_santri(
        &self,
        id: &str,
        sekarang: SystemTime,
    ) -> impl Future<Output = Result<Option<String>, GalatPenyimpanan>> + Send;
}
