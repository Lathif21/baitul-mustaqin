//! Pencocokan kab/kota data lama (IMP-03, D-69): otomatis setelah file dibaca, lalu antrean
//! yang diputuskan Admin per teks.

use crate::bersama::GalatPenyimpanan;
use crate::features::impor::domain::{
    GagalPencocokan, KeputusanAdmin, Pencocokan, RepositoriPencocokan, cocokkan_pasti,
    saran_terdekat,
};
use crate::features::wilayah::domain::{Kabkota, RepositoriWilayah};

/// Dijalankan job pembaca setelah semua baris batch tersimpan. Aman diulang: hanya teks tanpa
/// keputusan yang dicocokkan.
pub struct CocokkanKabkota<P, W> {
    pencocokan: P,
    wilayah: W,
}

impl<P: RepositoriPencocokan, W: RepositoriWilayah> CocokkanKabkota<P, W> {
    pub fn new(pencocokan: P, wilayah: W) -> Self {
        Self {
            pencocokan,
            wilayah,
        }
    }

    pub async fn jalankan(&self, batch_id: &str) -> Result<(), GalatPenyimpanan> {
        let kunci = self.pencocokan.kunci_tanpa_keputusan(batch_id).await?;
        if kunci.is_empty() {
            return Ok(());
        }
        let daftar = self.wilayah.daftar_kabkota().await?;
        for satu in &kunci {
            let kode = cocokkan_pasti(satu, &daftar);
            self.pencocokan.simpan_otomatis(satu, kode.as_ref()).await?;
        }
        Ok(())
    }
}

pub struct DaftarPencocokan<P> {
    pencocokan: P,
}

impl<P: RepositoriPencocokan> DaftarPencocokan<P> {
    pub fn new(pencocokan: P) -> Self {
        Self { pencocokan }
    }

    pub async fn jalankan(&self) -> Result<Vec<Pencocokan>, GalatPenyimpanan> {
        self.pencocokan.daftar().await
    }
}

/// Satu teks beserta saran terdekat dan semua kab/kota untuk dipilih.
pub struct HalamanPencocokan {
    pub pencocokan: Pencocokan,
    pub saran: Vec<Kabkota>,
    pub semua_kabkota: Vec<Kabkota>,
}

pub struct LihatPencocokan<P, W> {
    pencocokan: P,
    wilayah: W,
}

impl<P: RepositoriPencocokan, W: RepositoriWilayah> LihatPencocokan<P, W> {
    pub fn new(pencocokan: P, wilayah: W) -> Self {
        Self {
            pencocokan,
            wilayah,
        }
    }

    /// `None` bila pencocokan tidak ada.
    pub async fn jalankan(&self, id: &str) -> Result<Option<HalamanPencocokan>, GalatPenyimpanan> {
        let Some(pencocokan) = self.pencocokan.temukan(id).await? else {
            return Ok(None);
        };
        let semua_kabkota = self.wilayah.daftar_kabkota().await?;
        let saran = saran_terdekat(&pencocokan.teks, &semua_kabkota)
            .into_iter()
            .cloned()
            .collect();
        Ok(Some(HalamanPencocokan {
            pencocokan,
            saran,
            semua_kabkota,
        }))
    }
}

pub struct PutuskanPencocokan<P, W> {
    pencocokan: P,
    wilayah: W,
}

impl<P: RepositoriPencocokan, W: RepositoriWilayah> PutuskanPencocokan<P, W> {
    pub fn new(pencocokan: P, wilayah: W) -> Self {
        Self {
            pencocokan,
            wilayah,
        }
    }

    pub async fn jalankan(&self, keputusan: &KeputusanAdmin) -> Result<(), GagalPencocokan> {
        if self.pencocokan.temukan(&keputusan.id).await?.is_none() {
            return Err(GagalPencocokan::TidakDitemukan);
        }
        let daftar = self.wilayah.daftar_kabkota().await?;
        if !daftar.iter().any(|kabkota| kabkota.kode == keputusan.kode) {
            return Err(GagalPencocokan::KabkotaTidakDikenal);
        }
        Ok(self.pencocokan.putuskan(keputusan).await?)
    }
}

#[cfg(test)]
#[path = "pencocokan_tests.rs"]
mod tests;
