//! Domain impor data lama: pembacaan baris (IMP-01), normalisasi (IMP-02), dan batch impor
//! (D-37, D-64).

mod baris_lama;
mod batch;
mod kabkota;
mod normalisasi;
mod pencocokan;
mod santri_lama;
mod susun_santri;
mod tanggal_lama;

use std::future::Future;

use crate::bersama::GalatPenyimpanan;

pub use baris_lama::{AlasanGagal, BarisLama, IsianEkor, Sel, baca_baris};
pub use batch::{
    BarisGagal, BarisPerluCek, BarisTerbaca, BatchBaru, BatchImpor, HasilBaris, HitunganBaris,
    LembarTidakTerbaca, RingkasanBatch, StatusBatch,
};
pub use kabkota::{cocokkan_pasti, kunci_kabkota, saran_terdekat};
pub use normalisasi::{
    BarisNormal, TanggalLahirLama, normalkan, normalkan_jenis_kelamin, normalkan_tanggal_lahir,
};
pub use pencocokan::{
    GagalPencocokan, KabkotaTerpilih, KeputusanAdmin, Pencocokan, RepositoriPencocokan,
};
pub use santri_lama::{
    AlasanPerluCek, BarisSiap, KedatanganLama, alasan_perlu_cek, calon_nik, kedatangan_lama,
    urutkan_untuk_nomor,
};
pub use susun_santri::{BarisDisimpan, HasilSimpan, TandaLama, kunci_baris, susun_santri};

/// Pembaca lembar kerja pertama file `.xls` atau `.xlsx`, baris demi baris.
pub trait PembacaLembar {
    fn baca(&self, isi: &[u8]) -> Result<Vec<Vec<Sel>>, LembarTidakTerbaca>;
}

/// File unggahan di disk privat, dihapus setelah dibaca (PRIV-05).
pub trait PenyimpanFileImpor {
    fn simpan(&self, isi: &[u8]) -> impl Future<Output = Result<String, GalatPenyimpanan>> + Send;

    fn baca(&self, path: &str) -> impl Future<Output = Result<Vec<u8>, GalatPenyimpanan>> + Send;

    fn hapus(&self, path: &str) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Antrean latar: job pembaca file dan job penyimpan santri hanya membawa ID batch (server.md).
pub trait AntreanImpor {
    fn kirim_baca(
        &self,
        batch_id: &str,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    fn kirim_simpan(
        &self,
        batch_id: &str,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Port penyimpanan baris terbaca menjadi santri (IMP-04 s.d. IMP-06, D-70).
pub trait RepositoriSimpanImpor {
    /// Menandai batch mulai disimpan; `false` bila sudah pernah ditandai.
    fn mulai_simpan(
        &self,
        batch_id: &str,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;

    /// Baris berstatus `terbaca`, dengan kab/kota hasil pencocokan.
    fn baris_siap(
        &self,
        batch_id: &str,
    ) -> impl Future<Output = Result<Vec<BarisSiap>, GalatPenyimpanan>> + Send;

    fn catat_baris(
        &self,
        baris: &BarisDisimpan,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Menghitung ringkasan batch dan menetapkan status akhirnya.
    fn selesai_simpan(
        &self,
        batch_id: &str,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Port penulisan batch impor dan barisnya.
pub trait RepositoriImpor {
    /// Mengembalikan ID batch baru berstatus `diproses`.
    fn buat(
        &self,
        batch: &BatchBaru,
    ) -> impl Future<Output = Result<String, GalatPenyimpanan>> + Send;

    fn batch(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<BatchImpor>, GalatPenyimpanan>> + Send;

    /// Menghapus baris yang sudah tersimpan untuk batch itu (agar job aman diulang) dan mencatat
    /// jumlah baris yang akan dibaca.
    fn mulai_baca(
        &self,
        id: &str,
        jumlah_baris: u32,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Menyimpan baris dan menambah hitungan baris yang sudah dibaca.
    fn simpan_baris(
        &self,
        id: &str,
        baris: &[BarisTerbaca],
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// File sudah dihapus: path file batch dikosongkan.
    fn selesai_baca(&self, id: &str) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Batch berhenti karena file tidak terbaca; `alasan` berupa kode.
    fn gagal(
        &self,
        id: &str,
        alasan: &'static str,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Port bacaan untuk halaman impor.
pub trait LaporanImpor {
    fn ringkasan(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<RingkasanBatch>, GalatPenyimpanan>> + Send;

    /// Batch terbaru lebih dulu.
    fn daftar(&self) -> impl Future<Output = Result<Vec<RingkasanBatch>, GalatPenyimpanan>> + Send;

    /// Baris gagal urut nomor baris, paling banyak `batas`.
    fn baris_gagal(
        &self,
        id: &str,
        batas: u32,
    ) -> impl Future<Output = Result<Vec<BarisGagal>, GalatPenyimpanan>> + Send;

    /// Baris perlu cek urut nomor baris, paling banyak `batas` (IMP-07).
    fn baris_perlu_cek(
        &self,
        id: &str,
        batas: u32,
    ) -> impl Future<Output = Result<Vec<BarisPerluCek>, GalatPenyimpanan>> + Send;
}
