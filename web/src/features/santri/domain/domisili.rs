//! Pindah domisili dan koreksi alamat (SAN-04, D-12, D-62).

use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::wilayah::domain::KodeWilayah;

use super::AlamatRapi;

/// Domisili terkini santri: cukup untuk memeriksa pindah dan koreksi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomisiliTerkini {
    pub id: String,
    pub kode_kabkota: KodeWilayah,
    pub berlaku_sejak: Tanggal,
}

/// Alamat yang sudah diperiksa: desanya ada, kab/kota diambil dari desa, RT/RW rapi.
pub struct AlamatDomisili {
    pub kode_desa: KodeWilayah,
    pub kode_kabkota: KodeWilayah,
    pub alamat: AlamatRapi,
}

/// Pindah domisili siap disimpan: domisili lama ditutup, domisili baru menjadi terkini.
pub struct DomisiliPindahan {
    pub santri_id: String,
    pub lama_id: String,
    pub lama_berlaku_sampai: Tanggal,
    pub baru: AlamatDomisili,
    pub berlaku_sejak: Tanggal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TanggalPindahTidakSah {
    #[error("tanggal pindah setelah hari ini")]
    DiMasaDepan,
    #[error("tanggal pindah tidak setelah domisili lama berlaku")]
    TidakSetelahDomisiliLama,
}

impl KodeKesalahan for TanggalPindahTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::DiMasaDepan => "tanggal_pindah_di_masa_depan",
            Self::TidakSetelahDomisiliLama => "tanggal_pindah_sebelum_domisili_lama",
        }
    }
}

/// Domisili lama berakhir sehari sebelum tanggal pindah, agar rentang riwayat tidak tumpang
/// tindih. Tanggal pindah boleh di masa lalu (pindah yang terlambat dicatat), tidak di masa depan.
pub fn akhir_domisili_lama(
    lama: &DomisiliTerkini,
    tanggal_pindah: Tanggal,
    hari_ini: Tanggal,
) -> Result<Tanggal, TanggalPindahTidakSah> {
    if tanggal_pindah > hari_ini {
        return Err(TanggalPindahTidakSah::DiMasaDepan);
    }
    if tanggal_pindah <= lama.berlaku_sejak {
        return Err(TanggalPindahTidakSah::TidakSetelahDomisiliLama);
    }
    Ok(tanggal_pindah.sehari_sebelumnya())
}

/// Isi tidak ditampilkan di Debug: berisi alamat (PRIV-01).
impl std::fmt::Debug for AlamatDomisili {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AlamatDomisili(..)")
    }
}

#[cfg(test)]
#[path = "domisili_tests.rs"]
mod tests;
