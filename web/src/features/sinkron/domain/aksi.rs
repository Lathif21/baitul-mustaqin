//! Aksi perangkat (OFF-02, D-78): ditulis lokal di pos lalu dikirim berurutan. Server menjalankan
//! aturan lagi; aksi dengan ID yang sudah ada dibalas dengan hasil tersimpan tanpa diproses ulang.

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::{ScanKeluarBaru, ScanMasukBaru};
use crate::features::log::domain::KonteksAksi;

use super::Penolakan;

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
    ScanMasuk(ScanMasukBaru),
    ScanKeluar(ScanKeluarBaru),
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

/// Scan masuk dan scan keluar lewat fitur kedatangan (KED-01, KED-02, D-79).
pub trait PenanganKedatangan {
    fn scan_masuk(
        &self,
        aksi: &AksiPerangkat,
        data: &ScanMasukBaru,
    ) -> impl Future<Output = Result<HasilAksi, GalatPenyimpanan>> + Send;

    fn scan_keluar(
        &self,
        aksi: &AksiPerangkat,
        data: &ScanKeluarBaru,
    ) -> impl Future<Output = Result<HasilAksi, GalatPenyimpanan>> + Send;
}
