//! Scan keluar dari pos (KED-02, D-78): waktu keluar beserta pengambilan barangnya. Keluar
//! sebelum seminggu boleh dengan alasan (OP-01, D-79); barang wajib dikembalikan dulu (D-29).

use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::penitipan::domain::Pengambilan;

/// Isi aksi `scan_keluar`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanKeluarBaru {
    pub kedatangan_id: String,
    pub alasan_keluar_awal: Option<String>,
    pub pengambilan: Option<Pengambilan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KedatanganAktif {
    pub id: String,
    pub waktu_masuk: SystemTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KedatanganKeluar {
    pub id: String,
    pub waktu_keluar: SystemTime,
    pub dicatat_oleh: String,
    pub alasan_keluar_awal: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalScanKeluar {
    #[error("kedatangan tidak ada atau sudah keluar")]
    KedatanganTidakAktif,
    #[error("waktu keluar tidak setelah waktu masuk")]
    WaktuKeluarTidakSah,
    #[error("keluar sebelum seminggu wajib dengan alasan")]
    AlasanKeluarAwalWajib,
    #[error("barang titipan belum dikembalikan")]
    BarangBelumDikembalikan,
    #[error("penitipan bukan milik kedatangan ini")]
    PenitipanTidakSesuai,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalScanKeluar {
    fn kode(&self) -> &'static str {
        match self {
            Self::KedatanganTidakAktif => "kedatangan_tidak_aktif",
            Self::WaktuKeluarTidakSah => "waktu_keluar_tidak_sah",
            Self::AlasanKeluarAwalWajib => "alasan_keluar_awal_wajib",
            Self::BarangBelumDikembalikan => "barang_belum_dikembalikan",
            Self::PenitipanTidakSesuai => "penitipan_tidak_sesuai",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}
