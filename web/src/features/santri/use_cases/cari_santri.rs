use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    FilterDaftar, HalamanDaftar, HasilCari, KataKunciSantri, ProfilSantri, RepositoriSantri,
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

/// Profil satu santri (SAN-05): `None` bila tidak ada atau di luar cakupan; handler menjawab 404
/// tanpa membedakannya (D-55).
pub struct LihatProfilSantri<S> {
    santri: S,
}

impl<S: RepositoriSantri> LihatProfilSantri<S> {
    pub fn new(santri: S) -> Self {
        Self { santri }
    }

    pub async fn jalankan(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<ProfilSantri>, GalatPenyimpanan> {
        self.santri.profil(id, cakupan).await
    }
}

/// Daftar santri dalam cakupan pengguna, bisa disaring yang kedatangan sebelumnya belum diisi
/// (SAN-06, D-55).
pub struct DaftarSantri<S> {
    santri: S,
}

impl<S: RepositoriSantri> DaftarSantri<S> {
    pub fn new(santri: S) -> Self {
        Self { santri }
    }

    pub async fn jalankan(
        &self,
        filter: &FilterDaftar,
        cakupan: &CakupanWilayah,
    ) -> Result<HalamanDaftar, GalatPenyimpanan> {
        self.santri.daftar(filter, cakupan).await
    }
}

#[cfg(test)]
#[path = "cari_santri_tests.rs"]
mod tests;
