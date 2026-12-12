//! Galat validasi NIK sebagai galat isian formulir santri, dipakai pendaftaran (SAN-01) dan
//! pelengkapan NIK (NIK-03).

use crate::features::nik::use_cases::GagalValidasiNik;
use crate::features::santri::domain::{BidangSantri, GalatBidang};

const NIK_DIPAKAI: GalatBidang = GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai");
/// Pemilik NIK berada di wilayah pengguna; pesannya mengarahkan untuk mencari santri itu.
const NIK_DIPAKAI_DI_WILAYAH: GalatBidang =
    GalatBidang::kode(BidangSantri::Nik, "nik_sudah_dipakai_di_wilayah");

pub(super) fn galat_nik(galat: &GagalValidasiNik) -> Vec<GalatBidang> {
    match galat {
        GagalValidasiNik::BukanEnamBelasDigit(galat) => {
            vec![GalatBidang::baru(BidangSantri::Nik, galat)]
        }
        GagalValidasiNik::TidakCocok(bagian) => bagian
            .iter()
            .map(|bagian| GalatBidang::baru(BidangSantri::Nik, bagian))
            .collect(),
        GagalValidasiNik::SudahDipakai { santri_id: Some(_) } => vec![NIK_DIPAKAI_DI_WILAYAH],
        GagalValidasiNik::SudahDipakai { santri_id: None } => vec![NIK_DIPAKAI],
        GagalValidasiNik::Penyimpanan(galat) => vec![GalatBidang::baru(BidangSantri::Nik, galat)],
    }
}

/// Pemilik NIK yang terlihat oleh pengguna, untuk tautan ke profilnya (NIK-02).
pub(super) fn pemilik_terlihat(galat: GagalValidasiNik) -> Option<String> {
    match galat {
        GagalValidasiNik::SudahDipakai { santri_id } => santri_id,
        GagalValidasiNik::BukanEnamBelasDigit(_)
        | GagalValidasiNik::TidakCocok(_)
        | GagalValidasiNik::Penyimpanan(_) => None,
    }
}

/// NIK yang bentrok di indeks unik saat disimpan (dua pengisian bersamaan).
pub(super) fn galat_nik_dipakai() -> GalatBidang {
    NIK_DIPAKAI
}
