//! Aksi scan masuk dan scan keluar diteruskan ke fitur kedatangan (KED-01, KED-02, D-79). Adaptor
//! kedatangan, penitipan, jenis barang, dan log disuntikkan oleh pemanggil.

use crate::bersama::GalatPenyimpanan;
use crate::features::kedatangan::domain::{RepositoriKedatangan, ScanKeluarBaru, ScanMasukBaru};
use crate::features::kedatangan::use_cases::{
    PortScanKeluar, PortScanMasuk, ScanKeluar, ScanMasuk,
};
use crate::features::log::domain::PencatatAktivitas;
use crate::features::penitipan::domain::{RepositoriJenisBarangPerangkat, RepositoriPenitipan};
use crate::features::sinkron::domain::{AksiPerangkat, HasilAksi, PenanganKedatangan, Penolakan};

pub struct PenanganKedatanganPos<K, P, J, L> {
    pub kedatangan: K,
    pub penitipan: P,
    pub jenis_barang: J,
    pub log: L,
}

impl<K, P, J, L> PenanganKedatangan for PenanganKedatanganPos<K, P, J, L>
where
    K: RepositoriKedatangan + Copy + Send + Sync,
    P: RepositoriPenitipan + Copy + Send + Sync,
    J: RepositoriJenisBarangPerangkat + Copy + Send + Sync,
    L: PencatatAktivitas + Copy + Send + Sync,
{
    async fn scan_masuk(
        &self,
        aksi: &AksiPerangkat,
        data: &ScanMasukBaru,
    ) -> Result<HasilAksi, GalatPenyimpanan> {
        let port = PortScanMasuk {
            kedatangan: self.kedatangan,
            penitipan: self.penitipan,
            jenis_barang: self.jenis_barang,
            log: self.log,
        };
        match ScanMasuk::new(port, aksi.konteks()).jalankan(data).await {
            Ok(()) => Ok(diterima()),
            Err(gagal) => Ok(HasilAksi::Ditolak(Penolakan::dari_scan_masuk(gagal)?)),
        }
    }

    async fn scan_keluar(
        &self,
        aksi: &AksiPerangkat,
        data: &ScanKeluarBaru,
    ) -> Result<HasilAksi, GalatPenyimpanan> {
        let port = PortScanKeluar {
            kedatangan: self.kedatangan,
            penitipan: self.penitipan,
            log: self.log,
        };
        match ScanKeluar::new(port, aksi.konteks()).jalankan(data).await {
            Ok(()) => Ok(diterima()),
            Err(gagal) => Ok(HasilAksi::Ditolak(Penolakan::dari_scan_keluar(gagal)?)),
        }
    }
}

fn diterima() -> HasilAksi {
    HasilAksi::Diterima {
        jenis_barang_id: None,
    }
}
