use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    HasilCari, KataKunciSantri, ProfilRingkas, RepositoriSantri,
};

/// Pencarian santri di web (SAN-03): hanya santri dalam cakupan pengguna (AUTH-03, D-55).
pub struct CariSantri<S> {
    santri: S,
}

impl<S: RepositoriSantri> CariSantri<S> {
    pub fn new(santri: S) -> Self {
        Self { santri }
    }

    pub async fn jalankan(
        &self,
        kata: &KataKunciSantri,
        cakupan: &CakupanWilayah,
    ) -> Result<HasilCari, GalatPenyimpanan> {
        self.santri.cari(kata, cakupan).await
    }
}

/// Ringkasan satu santri: `None` bila tidak ada atau di luar cakupan; handler menjawab 404 tanpa
/// membedakannya (D-55).
pub struct LihatRingkasanSantri<S> {
    santri: S,
}

impl<S: RepositoriSantri> LihatRingkasanSantri<S> {
    pub fn new(santri: S) -> Self {
        Self { santri }
    }

    pub async fn jalankan(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<ProfilRingkas>, GalatPenyimpanan> {
        self.santri.ringkasan(id, cakupan).await
    }
}

#[cfg(test)]
#[path = "cari_santri_tests.rs"]
mod tests;
