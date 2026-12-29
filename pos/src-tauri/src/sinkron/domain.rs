//! Sinkronisasi pos dengan server (OFF-02, OFF-03, PRIV-06, D-78, D-93): pemasangan perangkat,
//! kirim antrean aksi, tarik per tabel dengan cursor, dan foto santri. Port di sini dipenuhi
//! adaptor HTTP, SQLite, dan folder foto di `infrastructure/`.

use jiff::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Server menerima paling banyak 50 aksi per kiriman (D-78).
pub const BATAS_KIRIMAN: usize = 50;
/// Foto yang diunduh per putaran, agar satu putaran sinkron tetap singkat.
pub const BATAS_FOTO: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabelTarik {
    Santri,
    Kamar,
    Loker,
    JenisBarang,
    JenisBarangAlias,
    Izin,
    Kedatangan,
    Penitipan,
}

impl TabelTarik {
    /// Induk lebih dulu agar foreign key lokal terpenuhi; alias setelah jenis barang (D-92).
    pub const URUTAN: [Self; 8] = [
        Self::Santri,
        Self::Kamar,
        Self::Loker,
        Self::JenisBarang,
        Self::JenisBarangAlias,
        Self::Izin,
        Self::Kedatangan,
        Self::Penitipan,
    ];

    /// Nama tabel di API tarik dan di `status_sinkron`.
    pub fn nama(self) -> &'static str {
        match self {
            Self::Santri => "santri",
            Self::Kamar => "kamar",
            Self::Loker => "loker",
            Self::JenisBarang => "jenis_barang",
            Self::JenisBarangAlias => "jenis_barang_alias",
            Self::Izin => "izin",
            Self::Kedatangan => "kedatangan",
            Self::Penitipan => "penitipan",
        }
    }
}

/// Satu halaman API tarik: baris JSON apa adanya, dan cursor untuk halaman berikutnya.
#[derive(Debug, Clone, PartialEq)]
pub struct HalamanTarik {
    pub baris: Vec<Value>,
    pub cursor: Option<String>,
    pub is_selesai: bool,
}

/// Satu santri dari `GET /santri/{id}`: keadaannya saat ini di server.
#[derive(Debug, Clone, PartialEq)]
pub struct DataSantri {
    pub santri: Value,
    pub izin: Vec<Value>,
    pub kedatangan: Vec<Value>,
    pub penitipan: Vec<Value>,
}

/// Aksi perangkat yang menunggu dikirim, berurutan seperti terjadinya.
#[derive(Debug, Clone, PartialEq)]
pub struct AksiAntre {
    pub id: String,
    pub jenis: String,
    pub terjadi_at: String,
    pub pengguna_id: String,
    pub isi: Value,
    /// Hanya untuk perangkat: santri yang perlu ditarik ulang bila aksi ditolak. Tidak dikirim.
    pub santri_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HasilAksi {
    Diterima,
    Ditolak { kode: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilKirim {
    pub id: String,
    pub hasil: HasilAksi,
}

/// Perangkat pemilik token, dari `GET /perangkat`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perangkat {
    pub id: String,
    pub nama: String,
}

/// Pemasangan perangkat yang tersimpan; token perangkat tidak ada di sini (rust.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PengaturanPerangkat {
    pub alamat_server: String,
    pub perangkat: Perangkat,
    pub sinkron_terakhir_at: Option<Timestamp>,
}

/// Aksi yang ditolak server, menunggu ditinjau di web (OFF-02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AksiDitolak {
    pub id: String,
    pub jenis: String,
    pub terjadi_at: String,
    pub kode: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSinkron {
    #[error("server tidak terjangkau")]
    TidakTerjangkau,
    #[error("token perangkat tidak sah")]
    TokenTidakSah,
    #[error("server menolak: {0}")]
    Server(String),
    #[error("perangkat belum dipasang")]
    BelumDipasang,
    #[error("token perangkat tidak bisa dibaca: {0}")]
    Token(String),
    /// Token milik perangkat lain daripada yang sudah terpasang; data lokalnya tidak dicampur.
    #[error("token milik perangkat lain")]
    PerangkatBerbeda,
    #[error("folder foto gagal: {0}")]
    Foto(String),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl GagalSinkron {
    pub fn kode(&self) -> &'static str {
        match self {
            Self::TidakTerjangkau => "server_tidak_terjangkau",
            Self::TokenTidakSah => "token_tidak_sah",
            Self::Server(_) => "server_menolak",
            Self::BelumDipasang => "perangkat_belum_dipasang",
            Self::Token(_) => "token_tidak_terbaca",
            Self::PerangkatBerbeda => "perangkat_berbeda",
            Self::Foto(_) => "foto_gagal",
            Self::Penyimpanan(_) => "database_lokal_gagal",
        }
    }
}

/// Santri yang keadaannya disentuh aksi, untuk ditarik ulang setelah aksi ditolak.
pub fn santri_aksi(isi: &Value) -> Option<&str> {
    isi["santri_id"].as_str()
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
