//! Fake kedatangan per kamar untuk tes use case riwayat penghuni.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{PenghuniKamar, RentangWaktu, RepositoriPenghuniKamar};

/// Kedatangan dengan ID kamarnya; rentang yang diminta dicatat untuk diperiksa tes.
#[derive(Default)]
pub struct PenghuniKamarMemori {
    pub kedatangan: Vec<(String, PenghuniKamar)>,
    pub diminta: Mutex<Vec<RentangWaktu>>,
}

impl PenghuniKamarMemori {
    fn beririsan(penghuni: &PenghuniKamar, rentang: &RentangWaktu) -> bool {
        let belum_keluar = penghuni
            .waktu_keluar
            .is_none_or(|keluar| keluar > rentang.awal);
        penghuni.waktu_masuk < rentang.akhir && belum_keluar
    }
}

impl RepositoriPenghuniKamar for &PenghuniKamarMemori {
    async fn penghuni(
        &self,
        kamar_id: &str,
        rentang: &RentangWaktu,
    ) -> Result<Vec<PenghuniKamar>, GalatPenyimpanan> {
        if let Ok(mut diminta) = self.diminta.lock() {
            diminta.push(*rentang);
        }
        let mut hasil: Vec<PenghuniKamar> = self
            .kedatangan
            .iter()
            .filter(|(kamar, penghuni)| {
                kamar == kamar_id && PenghuniKamarMemori::beririsan(penghuni, rentang)
            })
            .map(|(_, penghuni)| penghuni.clone())
            .collect();
        hasil.sort_by_key(|penghuni| penghuni.waktu_masuk);
        Ok(hasil)
    }
}
