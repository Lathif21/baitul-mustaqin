use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{
    BulanWib, RepositoriRingkasanBeranda, RingkasanBeranda, TahunGrafik, TingkatSebaran,
    tahun_grafik,
};

/// Hari ini (WIB) dan tahun grafik yang diminta pengguna, bila ada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PermintaanBeranda {
    pub hari_ini: Tanggal,
    pub tahun: Option<i32>,
}

/// Ringkasan beranda dalam cakupan pengguna (D-68, D-55).
pub struct LihatRingkasanBeranda<R> {
    ringkasan: R,
}

impl<R: RepositoriRingkasanBeranda> LihatRingkasanBeranda<R> {
    pub fn new(ringkasan: R) -> Self {
        Self { ringkasan }
    }

    pub async fn jalankan(
        &self,
        permintaan: &PermintaanBeranda,
        cakupan: &CakupanWilayah,
    ) -> Result<RingkasanBeranda, GalatPenyimpanan> {
        let r = &self.ringkasan;
        let bulan_ini = BulanWib::dari_tanggal(permintaan.hari_ini);
        let tahun = self.tahun_grafik(permintaan, cakupan).await?;
        let tingkat = TingkatSebaran::untuk(cakupan);
        Ok(RingkasanBeranda {
            angka: r.angka(cakupan).await?,
            didaftarkan_bulan_ini: r.didaftarkan_pada(bulan_ini, cakupan).await?,
            didaftarkan_bulan_lalu: r.didaftarkan_pada(bulan_ini.sebelumnya(), cakupan).await?,
            pendaftaran_per_bulan: r.pendaftaran_per_bulan(tahun.terpilih, cakupan).await?,
            tahun_grafik: tahun,
            tingkat_sebaran: tingkat,
            sebaran: r.sebaran(tingkat, cakupan).await?,
            santri_baru_terakhir: r.santri_baru_terakhir(cakupan).await?,
        })
    }

    async fn tahun_grafik(
        &self,
        permintaan: &PermintaanBeranda,
        cakupan: &CakupanWilayah,
    ) -> Result<TahunGrafik, GalatPenyimpanan> {
        let pertama = self.ringkasan.tahun_pendaftaran_pertama(cakupan).await?;
        let tahun_ini = permintaan.hari_ini.tahun();
        Ok(tahun_grafik(permintaan.tahun, pertama, tahun_ini))
    }
}

#[cfg(test)]
#[path = "lihat_ringkasan_beranda_tests.rs"]
mod tests;
