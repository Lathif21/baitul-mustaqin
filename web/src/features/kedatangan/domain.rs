//! Domain kedatangan. Aturan pengecekan scan masuk dan keluar sebelum seminggu ada di crate
//! `aturan`, sama dengan yang dipakai pos (D-49).

mod riwayat;
mod scan_keluar;
mod scan_masuk;
mod waktu;

use std::future::Future;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::JenisKelamin;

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
