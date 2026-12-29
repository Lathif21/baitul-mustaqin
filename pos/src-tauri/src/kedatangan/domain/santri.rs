//! Keadaan santri dari salinan lokal, diterjemahkan ke masukan aturan bersama scan masuk.

use aturan::loker::JenisKelamin;
use aturan::scan_masuk::KeadaanSantri;
use jiff::Timestamp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IzinLokal {
    pub id: String,
    pub kedaluwarsa_at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeadaanSantriLokal {
    pub santri_id: String,
    pub jenis_kelamin: JenisKelamin,
    pub is_di_pondok: bool,
    /// Izin aktif dengan kedaluwarsa paling akhir, bila ada (satu izin aktif per santri, D-73).
    pub izin_aktif: Option<IzinLokal>,
    pub keluar_terakhir: Option<Timestamp>,
    pub is_nik_valid: bool,
}

impl KeadaanSantriLokal {
    pub fn untuk_aturan(&self) -> KeadaanSantri {
        KeadaanSantri {
            is_di_pondok: self.is_di_pondok,
            izin_aktif_kedaluwarsa_at: self.izin_aktif.as_ref().map(|izin| izin.kedaluwarsa_at),
            keluar_terakhir: self.keluar_terakhir,
            is_nik_valid: self.is_nik_valid,
        }
    }
}
