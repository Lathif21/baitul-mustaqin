//! Fake port ringkasan beranda di memori untuk tes unit use case.

use std::collections::BTreeMap;
use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{
    AngkaSantri, BATAS_DAFTAR_BERANDA, BulanWib, JenisKelamin, JumlahWilayah, PendaftaranPerBulan,
    RepositoriRingkasanBeranda, SantriBaruTerakhir, TingkatSebaran,
};

/// Santri sintetis seperlunya untuk ringkasan.
pub struct SantriRingkas {
    pub id: String,
    pub kabkota: KodeWilayah,
    pub kecamatan: String,
    pub jenis_kelamin: JenisKelamin,
    /// Tanggal WIB didaftarkan lewat formulir; kosong = data lama dari impor.
    pub didaftarkan: Option<Tanggal>,
    pub is_lengkap: bool,
}

#[derive(Default)]
pub struct RingkasanBerandaMemori {
    pub santri: Vec<SantriRingkas>,
}

impl RingkasanBerandaMemori {
    fn dalam<'a>(&'a self, cakupan: &'a CakupanWilayah) -> impl Iterator<Item = &'a SantriRingkas> {
        self.santri
            .iter()
            .filter(|s| cakupan.is_mencakup(&s.kabkota))
    }

    fn baru<'a>(&'a self, cakupan: &'a CakupanWilayah) -> impl Iterator<Item = Tanggal> + 'a {
        self.dalam(cakupan).filter_map(|s| s.didaftarkan)
    }
}

fn jumlah(iter: impl Iterator) -> u64 {
    iter.count() as u64
}

impl RepositoriRingkasanBeranda for &RingkasanBerandaMemori {
    async fn angka(&self, cakupan: &CakupanWilayah) -> Result<AngkaSantri, GalatPenyimpanan> {
        let putra = |s: &&SantriRingkas| s.jenis_kelamin == JenisKelamin::L;
        Ok(AngkaSantri {
            total: jumlah(self.dalam(cakupan)),
            putra: jumlah(self.dalam(cakupan).filter(putra)),
            putri: jumlah(self.dalam(cakupan).filter(|s| !putra(s))),
            belum_lengkap: jumlah(self.dalam(cakupan).filter(|s| !s.is_lengkap)),
        })
    }

    async fn didaftarkan_pada(
        &self,
        bulan: BulanWib,
        cakupan: &CakupanWilayah,
    ) -> Result<u64, GalatPenyimpanan> {
        let cocok = self
            .baru(cakupan)
            .filter(|t| BulanWib::dari_tanggal(*t) == bulan);
        Ok(jumlah(cocok))
    }

    async fn tahun_pendaftaran_pertama(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<i32>, GalatPenyimpanan> {
        Ok(self.baru(cakupan).map(Tanggal::tahun).min())
    }

    async fn pendaftaran_per_bulan(
        &self,
        tahun: i32,
        cakupan: &CakupanWilayah,
    ) -> Result<PendaftaranPerBulan, GalatPenyimpanan> {
        let mut per_bulan = [0; 12];
        for tanggal in self.baru(cakupan).filter(|t| t.tahun() == tahun) {
            per_bulan[usize::from(tanggal.bulan()) - 1] += 1;
        }
        Ok(per_bulan)
    }

    async fn sebaran(
        &self,
        tingkat: TingkatSebaran,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<JumlahWilayah>, GalatPenyimpanan> {
        let mut per_wilayah = BTreeMap::<String, u64>::new();
        for santri in self.dalam(cakupan) {
            let nama = match tingkat {
                TingkatSebaran::Kabkota => santri.kabkota.nilai().to_owned(),
                TingkatSebaran::Kecamatan => santri.kecamatan.clone(),
            };
            *per_wilayah.entry(nama).or_default() += 1;
        }
        let mut sebaran: Vec<_> = per_wilayah
            .into_iter()
            .map(|(nama, jumlah)| JumlahWilayah { nama, jumlah })
            .collect();
        sebaran.sort_by_key(|wilayah| std::cmp::Reverse(wilayah.jumlah));
        sebaran.truncate(BATAS_DAFTAR_BERANDA);
        Ok(sebaran)
    }

    async fn santri_baru_terakhir(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<Vec<SantriBaruTerakhir>, GalatPenyimpanan> {
        let mut baru: Vec<_> = self
            .dalam(cakupan)
            .filter(|s| s.didaftarkan.is_some())
            .collect();
        baru.sort_by_key(|s| std::cmp::Reverse(s.didaftarkan));
        Ok(baru
            .into_iter()
            .take(BATAS_DAFTAR_BERANDA)
            .map(|s| SantriBaruTerakhir {
                id: s.id.clone(),
                nomor: None,
                nama: format!("Santri {}", s.id),
                nama_kabkota: None,
                didaftarkan: SystemTime::UNIX_EPOCH,
            })
            .collect())
    }
}
