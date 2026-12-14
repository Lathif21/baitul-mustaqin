//! Fake tinjauan aksi pos untuk tes use case (OFF-02, D-83).

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{
    AksiDitolak, FilterAksiPos, HalamanAksiPos, RepositoriTinjauan, StatusTinjauan, TandaTinjau,
    Tinjauan,
};

/// Aksi ditolak beserta kab/kota domisili santrinya; `None` bila aksi tidak menunjuk santri.
#[derive(Default)]
pub struct TinjauanMemori {
    pub aksi: Mutex<Vec<(Option<KodeWilayah>, AksiDitolak)>>,
}

impl TinjauanMemori {
    pub fn dengan(aksi: Vec<(Option<KodeWilayah>, AksiDitolak)>) -> Self {
        Self {
            aksi: Mutex::new(aksi),
        }
    }

    fn terlihat(&self, cakupan: &CakupanWilayah) -> Vec<AksiDitolak> {
        let aksi = self.aksi.lock().unwrap();
        let dalam = |kabkota: &Option<KodeWilayah>| match cakupan {
            CakupanWilayah::Semua => true,
            CakupanWilayah::Kabkota(kode) => kabkota.as_ref() == Some(kode),
        };
        let terlihat = aksi.iter().filter(|(kabkota, _)| dalam(kabkota));
        terlihat.map(|(_, satu)| satu.clone()).collect()
    }
}

fn status(aksi: &AksiDitolak) -> StatusTinjauan {
    match aksi.tinjauan {
        Some(_) => StatusTinjauan::SudahDitinjau,
        None => StatusTinjauan::PerluDitinjau,
    }
}

impl RepositoriTinjauan for &TinjauanMemori {
    async fn daftar(
        &self,
        filter: &FilterAksiPos,
        cakupan: &CakupanWilayah,
    ) -> Result<HalamanAksiPos, GalatPenyimpanan> {
        let mut aksi = self.terlihat(cakupan);
        aksi.retain(|satu| status(satu) == filter.status);
        aksi.sort_by_key(|satu| std::cmp::Reverse(satu.terjadi_at));
        Ok(HalamanAksiPos {
            aksi,
            ada_berikutnya: false,
        })
    }

    async fn jumlah_perlu_ditinjau(
        &self,
        cakupan: &CakupanWilayah,
    ) -> Result<u64, GalatPenyimpanan> {
        let aksi = self.terlihat(cakupan);
        let perlu = aksi.iter().filter(|satu| satu.tinjauan.is_none());
        Ok(perlu.count() as u64)
    }

    async fn temukan(
        &self,
        aksi_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<AksiDitolak>, GalatPenyimpanan> {
        let aksi = self.terlihat(cakupan);
        Ok(aksi.into_iter().find(|satu| satu.id == aksi_id))
    }

    async fn tandai(&self, tanda: &TandaTinjau) -> Result<(), GalatPenyimpanan> {
        let mut aksi = self.aksi.lock().unwrap();
        let satu = aksi.iter_mut().find(|(_, satu)| satu.id == tanda.aksi_id);
        if let Some((_, satu)) = satu {
            satu.tinjauan = Some(Tinjauan {
                oleh: tanda.oleh.clone(),
                waktu: tanda.waktu,
                catatan: tanda.catatan.teks().to_owned(),
            });
        }
        Ok(())
    }
}

impl TinjauanMemori {
    pub fn temukan_uji(&self, aksi_id: &str) -> AksiDitolak {
        let aksi = self.aksi.lock().unwrap();
        let satu = aksi.iter().find(|(_, satu)| satu.id == aksi_id);
        satu.unwrap().1.clone()
    }
}
