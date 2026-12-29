//! Fake port izin dan kedatangan di memori untuk tes unit use case.

use std::cmp::Reverse;
use std::sync::Mutex;
use std::time::SystemTime;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::KodeWilayah;

use super::domain::{
    BarisIzin, FilterIzin, HalamanIzin, IzinAktif, IzinBaru, IzinTersimpan, KeadaanKedatangan,
    Pembaca, Pembatalan, PortKedatangan, RepositoriIzin, SantriIzin, StatusIzin, StatusTersimpan,
    UKURAN_HALAMAN_IZIN,
};

/// Santri sintetis seperlunya: domisili kab/kota, NIK, dan DPD kab/kota itu.
pub struct SantriMemori {
    pub id: String,
    pub kabkota: KodeWilayah,
    pub is_nik_valid: bool,
    pub dpd_id: Option<String>,
}

#[derive(Clone)]
pub struct IzinMemoriBaris {
    pub izin: IzinBaru,
    pub id: String,
    pub kabkota: KodeWilayah,
    pub status: StatusTersimpan,
    pub dibatalkan_oleh: Option<String>,
}

#[derive(Default)]
pub struct IzinMemori {
    pub santri: Vec<SantriMemori>,
    izin: Mutex<Vec<IzinMemoriBaris>>,
}

impl IzinMemori {
    pub fn dengan_santri(santri: Vec<SantriMemori>) -> Self {
        Self {
            santri,
            ..Self::default()
        }
    }

    pub fn semua_izin(&self) -> Vec<IzinMemoriBaris> {
        self.izin.lock().unwrap().clone()
    }

    fn kabkota_santri(&self, santri_id: &str) -> KodeWilayah {
        let santri = self.santri.iter().find(|s| s.id == santri_id).unwrap();
        santri.kabkota.clone()
    }

    fn izin_aktif(&self, santri_id: &str, sekarang: SystemTime) -> Option<IzinAktif> {
        let izin = self.izin.lock().unwrap();
        let aktif = izin.iter().find(|baris| {
            baris.izin.santri_id == santri_id && status_pada(baris, sekarang) == StatusIzin::Aktif
        });
        aktif.map(|baris| IzinAktif {
            id: baris.id.clone(),
            diterbitkan_at: baris.izin.diterbitkan_at,
            kedaluwarsa_at: baris.izin.kedaluwarsa_at,
        })
    }
}

fn status_pada(baris: &IzinMemoriBaris, sekarang: SystemTime) -> StatusIzin {
    StatusIzin::pada(baris.status, baris.izin.kedaluwarsa_at, sekarang)
}

impl RepositoriIzin for &IzinMemori {
    async fn santri(
        &self,
        santri_id: &str,
        pembaca: &Pembaca<'_>,
    ) -> Result<Option<SantriIzin>, GalatPenyimpanan> {
        let (cakupan, sekarang) = (pembaca.cakupan, pembaca.sekarang);
        let santri = self.santri.iter().find(|s| s.id == santri_id);
        let santri = santri.filter(|s| cakupan.is_mencakup(&s.kabkota));
        Ok(santri.map(|s| SantriIzin {
            id: s.id.clone(),
            nomor: None,
            nama: format!("Santri {}", s.id),
            nama_kabkota: Some(s.kabkota.nilai().to_owned()),
            is_nik_valid: s.is_nik_valid,
            dpd_id: s.dpd_id.clone(),
            izin_aktif: self.izin_aktif(&s.id, sekarang),
        }))
    }

    async fn simpan(&self, izin: &IzinBaru) -> Result<String, GalatPenyimpanan> {
        let kabkota = self.kabkota_santri(&izin.santri_id);
        let mut semua = self.izin.lock().unwrap();
        let id = format!("izin-{}", semua.len() + 1);
        semua.push(IzinMemoriBaris {
            izin: izin.clone(),
            id: id.clone(),
            kabkota,
            status: StatusTersimpan::Aktif,
            dibatalkan_oleh: None,
        });
        Ok(id)
    }

    async fn temukan(
        &self,
        izin_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<IzinTersimpan>, GalatPenyimpanan> {
        let semua = self.izin.lock().unwrap();
        let izin = semua.iter().find(|baris| baris.id == izin_id);
        let izin = izin.filter(|baris| cakupan.is_mencakup(&baris.kabkota));
        Ok(izin.map(|baris| IzinTersimpan {
            id: baris.id.clone(),
            santri_id: baris.izin.santri_id.clone(),
            status: baris.status,
            kedaluwarsa_at: baris.izin.kedaluwarsa_at,
        }))
    }

    async fn batalkan(&self, pembatalan: &Pembatalan) -> Result<(), GalatPenyimpanan> {
        let mut semua = self.izin.lock().unwrap();
        if let Some(baris) = semua
            .iter_mut()
            .find(|baris| baris.id == pembatalan.izin_id)
        {
            baris.status = StatusTersimpan::Dibatalkan;
            baris.dibatalkan_oleh = pembatalan.oleh.clone();
        }
        Ok(())
    }

    async fn daftar(
        &self,
        filter: &FilterIzin,
        pembaca: &Pembaca<'_>,
    ) -> Result<HalamanIzin, GalatPenyimpanan> {
        let cocok = self.cocok(filter, pembaca);
        let ukuran = UKURAN_HALAMAN_IZIN as usize;
        let lewati = (filter.halaman.max(1) as usize - 1) * ukuran;
        let sekarang = pembaca.sekarang;
        let mut izin: Vec<_> = cocok
            .iter()
            .skip(lewati)
            .map(|b| baris(b, sekarang))
            .collect();
        let ada_berikutnya = izin.len() > ukuran;
        izin.truncate(ukuran);
        Ok(HalamanIzin {
            izin,
            ada_berikutnya,
        })
    }
}

impl IzinMemori {
    /// Izin dalam cakupan dengan status yang diminta, terbaru lebih dulu.
    fn cocok(&self, filter: &FilterIzin, pembaca: &Pembaca<'_>) -> Vec<IzinMemoriBaris> {
        let mut cocok: Vec<_> = self
            .semua_izin()
            .into_iter()
            .filter(|baris| pembaca.cakupan.is_mencakup(&baris.kabkota))
            .filter(|baris| {
                let status = status_pada(baris, pembaca.sekarang);
                filter.status.is_none_or(|diminta| diminta == status)
            })
            .collect();
        cocok.sort_by_key(|baris| Reverse(baris.izin.diterbitkan_at));
        cocok
    }
}

fn baris(baris: &IzinMemoriBaris, sekarang: SystemTime) -> BarisIzin {
    BarisIzin {
        id: baris.id.clone(),
        santri_id: baris.izin.santri_id.clone(),
        nomor_santri: None,
        nama_santri: format!("Santri {}", baris.izin.santri_id),
        nama_kabkota: baris.kabkota.nilai().to_owned(),
        diterbitkan_at: baris.izin.diterbitkan_at,
        kedaluwarsa_at: baris.izin.kedaluwarsa_at,
        status: status_pada(baris, sekarang),
        penerbit: baris.izin.diterbitkan_oleh.clone(),
    }
}

/// Kedatangan tetap untuk tes.
pub struct KedatanganMemori(pub KeadaanKedatangan);

impl PortKedatangan for &KedatanganMemori {
    async fn keadaan(&self, _santri_id: &str) -> Result<KeadaanKedatangan, GalatPenyimpanan> {
        Ok(self.0)
    }
}
