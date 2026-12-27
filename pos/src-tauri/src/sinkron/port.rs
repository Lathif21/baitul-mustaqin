//! Port sinkronisasi: server (API pos), database lokal, folder foto, dan token perangkat.

use std::future::Future;

use jiff::Timestamp;

use super::domain::{
    AksiAntre, AksiDitolak, DataSantri, GagalSinkron, HalamanTarik, HasilKirim,
    PengaturanPerangkat, Perangkat, TabelTarik,
};
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

type Hasil<T> = Result<T, GagalSinkron>;
type HasilLokal<T> = Result<T, GalatPenyimpanan>;

pub trait ServerSinkron {
    fn perangkat(&self) -> impl Future<Output = Hasil<Perangkat>> + Send;

    fn kirim(&self, aksi: &[AksiAntre]) -> impl Future<Output = Hasil<Vec<HasilKirim>>> + Send;

    fn tarik(
        &self,
        tabel: TabelTarik,
        cursor: Option<&str>,
    ) -> impl Future<Output = Hasil<HalamanTarik>> + Send;

    /// `None` bila santri tidak ada atau sudah dihapus di server.
    fn santri(&self, santri_id: &str) -> impl Future<Output = Hasil<Option<DataSantri>>> + Send;

    /// `None` bila santri tanpa foto, atau tanpa izin aktif dan kedatangan aktif (PRIV-06).
    fn foto(&self, santri_id: &str) -> impl Future<Output = Hasil<Option<Vec<u8>>>> + Send;
}

/// Antrean aksi dan daftar perlu ditinjau.
pub trait PenyimpananAntrean {
    fn antrean(&self, batas: usize) -> impl Future<Output = HasilLokal<Vec<AksiAntre>>> + Send;

    fn jumlah_antrean(&self) -> impl Future<Output = HasilLokal<u32>> + Send;

    /// Diterima keluar dari antrean; ditolak pindah ke perlu ditinjau dengan kodenya.
    fn selesaikan(
        &self,
        hasil: &[HasilKirim],
        sekarang: Timestamp,
    ) -> impl Future<Output = HasilLokal<()>> + Send;

    /// Santri pemilik kedatangan lokal, untuk aksi yang isinya hanya membawa kedatangan.
    fn santri_kedatangan(
        &self,
        kedatangan_id: &str,
    ) -> impl Future<Output = HasilLokal<Option<String>>> + Send;

    fn perlu_ditinjau(&self) -> impl Future<Output = HasilLokal<Vec<AksiDitolak>>> + Send;

    /// "Sudah ditinjau di web": dihapus manual oleh Admin (D-93).
    fn hapus_tinjauan(&self, aksi_id: &str) -> impl Future<Output = HasilLokal<()>> + Send;
}

/// Salinan data dari server dan cursor tarik per tabel.
pub trait PenyimpananSalinan {
    fn cursor(&self, tabel: TabelTarik) -> impl Future<Output = HasilLokal<Option<String>>> + Send;

    /// Baris halaman dan cursor barunya ditulis dalam satu transaksi.
    fn terapkan(
        &self,
        tabel: TabelTarik,
        halaman: &HalamanTarik,
    ) -> impl Future<Output = HasilLokal<()>> + Send;

    /// Keadaan lokal santri diganti keadaan server.
    fn ganti_santri(&self, data: &DataSantri) -> impl Future<Output = HasilLokal<()>> + Send;

    fn hapus_santri(&self, santri_id: &str) -> impl Future<Output = HasilLokal<()>> + Send;
}

/// Catatan foto di database lokal (PRIV-06).
pub trait PenyimpananCatatanFoto {
    /// Semua santri dengan izin aktif atau kedatangan aktif: hanya foto mereka yang boleh ada.
    fn santri_perlu_foto(&self) -> impl Future<Output = HasilLokal<Vec<String>>> + Send;

    fn catat_foto(
        &self,
        santri_id: &str,
        path: &str,
    ) -> impl Future<Output = HasilLokal<()>> + Send;

    fn hapus_catatan_foto(&self, santri_id: &str) -> impl Future<Output = HasilLokal<()>> + Send;
}

/// File foto di folder data aplikasi, satu file per santri bernama ID santri.
pub trait FolderFoto {
    /// ID santri yang fotonya ada di folder, termasuk sisa santri yang sudah dihapus.
    fn daftar(&self) -> Hasil<Vec<String>>;

    fn tulis(&self, santri_id: &str, isi: &[u8]) -> Hasil<String>;

    fn hapus(&self, santri_id: &str) -> Hasil<()>;
}

pub trait PenyimpananPengaturan {
    fn baca_pengaturan(
        &self,
    ) -> impl Future<Output = HasilLokal<Option<PengaturanPerangkat>>> + Send;

    fn simpan_pengaturan(
        &self,
        pengaturan: &PengaturanPerangkat,
    ) -> impl Future<Output = HasilLokal<()>> + Send;

    fn catat_sinkron(&self, sekarang: Timestamp) -> impl Future<Output = HasilLokal<()>> + Send;
}

/// Token perangkat di Windows Credential Manager (rust.md).
pub trait BrankasToken {
    fn simpan_token(&self, token: &str) -> Hasil<()>;
}
