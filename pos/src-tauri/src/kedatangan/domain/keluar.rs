//! Scan keluar di pos (KED-02, TTP-03): keluar sebelum seminggu wajib dengan alasan (OP-01,
//! D-79), dan barang titipan wajib dikonfirmasi dikembalikan dulu (D-28, D-29). Kode penolakan
//! sama dengan server.

use std::future::Future;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::PANJANG_KETERANGAN_MAKS;
use crate::penyimpanan::infrastructure::GalatPenyimpanan;

/// Kedatangan aktif santri di salinan lokal, lengkap dengan penitipannya.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KedatanganAktifLokal {
    pub id: String,
    pub santri_id: String,
    pub kamar_nomor: String,
    pub waktu_masuk: Timestamp,
    pub penitipan: Option<PenitipanLokal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PenitipanLokal {
    pub id: String,
    /// Dicocokkan di Rust, jadi tidak dikirim ke tampilan.
    #[serde(skip)]
    pub kode_tanda_terima: String,
    pub loker_kode: String,
    pub barang: Vec<BarangLokal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BarangLokal {
    pub jenis: String,
    pub jumlah: u32,
    pub keterangan: Option<String>,
}

/// Bukti barang dikembalikan: QR tanda terima, atau kartu santri bila tanda terima hilang (D-28).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "cara", rename_all = "snake_case")]
pub enum KonfirmasiPengambilan {
    /// Kode hasil scan, tanpa awalan `TT-`.
    TandaTerima {
        kode: String,
    },
    KartuSantri {
        santri_id: String,
    },
}

/// Isian Admin di layar scan keluar.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IsianKeluar {
    pub alasan_keluar_awal: Option<String>,
    pub pengambilan: Option<KonfirmasiPengambilan>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaraAmbil {
    TandaTerima,
    KartuSantri,
}

impl CaraAmbil {
    pub fn kode(self) -> &'static str {
        match self {
            Self::TandaTerima => "tanda_terima",
            Self::KartuSantri => "kartu_santri",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PengambilanSah {
    pub penitipan_id: String,
    pub cara: CaraAmbil,
}

/// Isian yang lolos pemeriksaan, siap menjadi aksi `scan_keluar`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeluarSah {
    pub alasan_keluar_awal: Option<String>,
    pub pengambilan: Option<PengambilanSah>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PenolakanKeluar {
    #[error("santri tidak punya kedatangan aktif")]
    KedatanganTidakAktif,
    #[error("waktu keluar tidak setelah waktu masuk")]
    WaktuKeluarTidakSah,
    #[error("keluar sebelum seminggu wajib dengan alasan")]
    AlasanKeluarAwalWajib,
    #[error("alasan keluar terlalu panjang")]
    AlasanTerlaluPanjang,
    #[error("barang titipan belum dikembalikan")]
    BarangBelumDikembalikan,
    #[error("penitipan bukan milik kedatangan ini")]
    PenitipanTidakSesuai,
}

impl PenolakanKeluar {
    pub fn kode(self) -> &'static str {
        match self {
            Self::KedatanganTidakAktif => "kedatangan_tidak_aktif",
            Self::WaktuKeluarTidakSah => "waktu_keluar_tidak_sah",
            Self::AlasanKeluarAwalWajib => "alasan_keluar_awal_wajib",
            Self::AlasanTerlaluPanjang => "alasan_terlalu_panjang",
            Self::BarangBelumDikembalikan => "barang_belum_dikembalikan",
            Self::PenitipanTidakSesuai => "penitipan_tidak_sesuai",
        }
    }
}

/// Pemeriksaan scan keluar, dalam urutan yang sama dengan server.
pub fn periksa_keluar(
    kedatangan: &KedatanganAktifLokal,
    isian: &IsianKeluar,
    waktu_keluar: Timestamp,
) -> Result<KeluarSah, PenolakanKeluar> {
    if waktu_keluar <= kedatangan.waktu_masuk {
        return Err(PenolakanKeluar::WaktuKeluarTidakSah);
    }
    let alasan = isian.alasan_keluar_awal.as_deref();
    Ok(KeluarSah {
        alasan_keluar_awal: alasan_keluar_awal(kedatangan.waktu_masuk, waktu_keluar, alasan)?,
        pengambilan: periksa_pengambilan(kedatangan, isian.pengambilan.as_ref())?,
    })
}

/// Alasan hanya dikirim bila keluar sebelum seminggu (OP-01).
fn alasan_keluar_awal(
    masuk: Timestamp,
    keluar: Timestamp,
    alasan: Option<&str>,
) -> Result<Option<String>, PenolakanKeluar> {
    if !aturan::kedatangan::is_keluar_sebelum_seminggu(masuk, keluar) {
        return Ok(None);
    }
    let alasan = alasan.map(str::trim).filter(|teks| !teks.is_empty());
    let alasan = alasan.ok_or(PenolakanKeluar::AlasanKeluarAwalWajib)?;
    if alasan.chars().count() > PANJANG_KETERANGAN_MAKS {
        return Err(PenolakanKeluar::AlasanTerlaluPanjang);
    }
    Ok(Some(alasan.to_owned()))
}

/// Penitipan aktif wajib diambil di scan keluar yang sama, dengan bukti milik santri ini (D-29).
pub fn periksa_pengambilan(
    kedatangan: &KedatanganAktifLokal,
    konfirmasi: Option<&KonfirmasiPengambilan>,
) -> Result<Option<PengambilanSah>, PenolakanKeluar> {
    let Some(penitipan) = &kedatangan.penitipan else {
        return match konfirmasi {
            Some(_) => Err(PenolakanKeluar::PenitipanTidakSesuai),
            None => Ok(None),
        };
    };
    let konfirmasi = konfirmasi.ok_or(PenolakanKeluar::BarangBelumDikembalikan)?;
    let cara = cara_ambil(kedatangan, penitipan, konfirmasi)?;
    Ok(Some(PengambilanSah {
        penitipan_id: penitipan.id.clone(),
        cara,
    }))
}

fn cara_ambil(
    kedatangan: &KedatanganAktifLokal,
    penitipan: &PenitipanLokal,
    konfirmasi: &KonfirmasiPengambilan,
) -> Result<CaraAmbil, PenolakanKeluar> {
    let (cara, is_cocok) = match konfirmasi {
        KonfirmasiPengambilan::TandaTerima { kode } => (
            CaraAmbil::TandaTerima,
            penitipan.kode_tanda_terima.strip_prefix("TT-") == Some(kode.as_str()),
        ),
        KonfirmasiPengambilan::KartuSantri { santri_id } => {
            (CaraAmbil::KartuSantri, *santri_id == kedatangan.santri_id)
        }
    };
    if is_cocok {
        Ok(cara)
    } else {
        Err(PenolakanKeluar::PenitipanTidakSesuai)
    }
}

/// Satu scan keluar yang siap ditulis: tabel lokal dan antrean aksi dalam satu transaksi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekamanScanKeluar {
    pub aksi_id: String,
    pub pengguna_id: String,
    pub terjadi_at: Timestamp,
    /// Dibulatkan ke awal menit, sama dengan server (D-79).
    pub waktu_keluar: Timestamp,
    pub kedatangan_id: String,
    pub santri_id: String,
    pub keluar: KeluarSah,
}

pub trait PenyimpananKeluar {
    fn kedatangan_aktif(
        &self,
        santri_id: &str,
    ) -> impl Future<Output = Result<Option<KedatanganAktifLokal>, GalatPenyimpanan>> + Send;

    fn simpan_scan_keluar(
        &self,
        rekaman: &RekamanScanKeluar,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "keluar_tests.rs"]
mod tests;
