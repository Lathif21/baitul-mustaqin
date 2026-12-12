//! Aksi perangkat (OFF-02, D-78): ditulis lokal di pos lalu dikirim berurutan. Server menjalankan
//! aturan lagi; aksi dengan ID yang sudah ada dibalas dengan hasil tersimpan tanpa diproses ulang.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::log::domain::KonteksAksi;

/// Aksi per kiriman; perangkat mengirim antreannya bertahap.
pub const BATAS_KIRIMAN: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AksiPerangkat {
    pub id: String,
    pub perangkat_id: String,
    pub pengguna_id: String,
    pub terjadi_at: SystemTime,
    /// Jenis seperti dikirim perangkat, disimpan apa adanya.
    pub jenis: String,
    /// Isi seperti dikirim perangkat (teks JSON), disimpan apa adanya.
    pub isi_mentah: String,
    pub isi: IsiAksi,
}

impl AksiPerangkat {
    /// Log aksi ini atas nama pengguna pos, pada waktu di perangkat (LOG-02).
    pub fn konteks(&self) -> KonteksAksi {
        KonteksAksi::pos(self.terjadi_at, &self.pengguna_id, &self.perangkat_id)
    }
}

/// Isi aksi `jenis_barang_baru`: ID buatan perangkat dan nama yang diketik (TTP-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JenisBarangBaru {
    pub jenis_barang_id: String,
    pub nama: String,
}

/// Isi yang sudah dibaca sesuai jenisnya.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IsiAksi {
    JenisBarangBaru(JenisBarangBaru),
    JenisTidakDikenal,
    TidakSah,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HasilAksi {
    /// `jenis_barang_id` diisi untuk aksi jenis barang: ID final di server.
    Diterima {
        jenis_barang_id: Option<String>,
    },
    Ditolak(Penolakan),
}

/// Alasan penolakan; `kode` sama di server, pos, dan pesan tampilan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Penolakan {
    PenggunaTidakBerwenang,
    JenisAksiTidakDikenal,
    IsiTidakSah,
    NamaJenisBarangKosong,
}

impl Penolakan {
    pub const SEMUA: [Self; 4] = [
        Self::PenggunaTidakBerwenang,
        Self::JenisAksiTidakDikenal,
        Self::IsiTidakSah,
        Self::NamaJenisBarangKosong,
    ];

    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|satu| satu.kode() == kode)
    }
}

impl KodeKesalahan for Penolakan {
    fn kode(&self) -> &'static str {
        match self {
            Self::PenggunaTidakBerwenang => "pengguna_tidak_berwenang",
            Self::JenisAksiTidakDikenal => "jenis_aksi_tidak_dikenal",
            Self::IsiTidakSah => "isi_tidak_sah",
            Self::NamaJenisBarangKosong => "nama_jenis_barang_kosong",
        }
    }
}

pub trait RepositoriAksi {
    fn hasil_tersimpan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<HasilAksi>, GalatPenyimpanan>> + Send;

    fn simpan(
        &self,
        aksi: &AksiPerangkat,
        hasil: &HasilAksi,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Pengguna pos harus aktif dan ber-role Admin (04-tech-setup, Sinkronisasi).
pub trait PemeriksaPengguna {
    fn is_admin_aktif(
        &self,
        pengguna_id: &str,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;
}

/// Menyatukan jenis barang baru dari pos lewat fitur penitipan (TTP-01).
pub trait PenanganJenisBarang {
    fn satukan(
        &self,
        aksi: &AksiPerangkat,
        jenis: &JenisBarangBaru,
    ) -> impl Future<Output = Result<HasilAksi, GalatPenyimpanan>> + Send;
}
