//! Domain kedatangan. Aturan pengecekan scan masuk dan keluar sebelum seminggu ada di crate
//! `aturan`, sama dengan yang dipakai pos (D-49).

mod enam_minggu;
mod koreksi;
mod penghuni;
mod riwayat;
mod scan_keluar;
mod scan_masuk;
mod waktu;

use std::future::Future;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::JenisKelamin;

pub use enam_minggu::{
    ENAM_MINGGU_HARI, KedatanganDiPondok, KedatanganEnamMinggu, PeringatanEnamMinggu,
    peringatan_enam_minggu,
};
pub use koreksi::{
    ALASAN_KOREKSI_MAKS, AlasanKoreksi, AlasanTidakSah, GagalKoreksi, KedatanganUntukKoreksi,
    KolomKoreksi, KoreksiBaru, KoreksiTercatat, PerubahanWaktu, WaktuKedatangan,
};
pub use penghuni::{
    PenghuniKamar, PilihanRiwayat, PilihanTidakSah, RENTANG_PALING_PANJANG_HARI, RentangWaktu,
    RepositoriPenghuniKamar,
};
pub use riwayat::{
    BarangTercatat, KedatanganTercatat, LamaTinggal, PenitipanTercatat, RiwayatKedatangan,
    StatusKedatangan,
};
pub use scan_keluar::{GagalScanKeluar, KedatanganAktif, KedatanganKeluar, ScanKeluarBaru};
pub use scan_masuk::{GagalScanMasuk, IzinAktif, KeadaanMasuk, KedatanganMasuk, ScanMasukBaru};
pub use waktu::bulatkan_menit;

pub trait RepositoriKedatangan {
    /// Keadaan santri yang belum dihapus, untuk pengecekan scan masuk.
    fn keadaan_masuk(
        &self,
        santri_id: &str,
    ) -> impl Future<Output = Result<Option<KeadaanMasuk>, GalatPenyimpanan>> + Send;

    fn jenis_kelamin_kamar(
        &self,
        kamar_id: &str,
    ) -> impl Future<Output = Result<Option<JenisKelamin>, GalatPenyimpanan>> + Send;

    /// Menulis kedatangan, menandai izinnya `dipakai`, dan menggeser `updated_at` santri.
    fn simpan_masuk(
        &self,
        kedatangan: &KedatanganMasuk,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    fn aktif(
        &self,
        kedatangan_id: &str,
    ) -> impl Future<Output = Result<Option<KedatanganAktif>, GalatPenyimpanan>> + Send;

    fn simpan_keluar(
        &self,
        kedatangan: &KedatanganKeluar,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Kedatangan santri untuk profil (SAN-05). Santri di luar cakupan atau yang dihapus tidak punya
/// kedatangan yang terlihat (D-55).
pub trait RepositoriRiwayatKedatangan {
    fn kedatangan_santri(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Vec<KedatanganTercatat>, GalatPenyimpanan>> + Send;
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanKoreksi {
    /// Rentang baru beririsan dengan kedatangan lain santri yang sama.
    #[error("kedatangan tumpang tindih")]
    TumpangTindih,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Koreksi kedatangan oleh Admin (KED-04). Hanya Admin yang memakainya, jadi tanpa cakupan.
pub trait RepositoriKoreksiKedatangan {
    /// Kedatangan santri yang belum dihapus.
    fn temukan(
        &self,
        kedatangan_id: &str,
    ) -> impl Future<Output = Result<Option<KedatanganUntukKoreksi>, GalatPenyimpanan>> + Send;

    /// Koreksi kedatangan itu, terbaru lebih dulu.
    fn riwayat_koreksi(
        &self,
        kedatangan_id: &str,
    ) -> impl Future<Output = Result<Vec<KoreksiTercatat>, GalatPenyimpanan>> + Send;

    /// Mengubah waktu kedatangan, menyimpan koreksinya, dan menggeser `updated_at` agar pos
    /// menarik perubahan itu. Menolak rentang yang beririsan dengan kedatangan lain santri itu.
    fn simpan(
        &self,
        koreksi: &KoreksiBaru,
    ) -> impl Future<Output = Result<(), GagalSimpanKoreksi>> + Send;
}

/// Kedatangan aktif untuk beranda (KED-05, D-68): santri yang dihapus atau di luar cakupan lewat
/// domisili terkini tidak terbaca (D-55).
pub trait RepositoriBerandaKedatangan {
    fn di_pondok(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Vec<KedatanganDiPondok>, GalatPenyimpanan>> + Send;

    fn jumlah_aktif(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<u64, GalatPenyimpanan>> + Send;
}
