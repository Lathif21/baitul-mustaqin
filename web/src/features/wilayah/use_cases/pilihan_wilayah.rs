use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah, Wilayah};

/// Wilayah yang sudah dipilih di formulir bertingkat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terpilih {
    pub provinsi: Option<KodeWilayah>,
    pub kabkota: Option<KodeWilayah>,
    pub kecamatan: Option<KodeWilayah>,
}

/// Pilihan setiap tingkat; tingkat yang induknya belum dipilih kosong.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DaftarPilihan {
    pub terpilih: Terpilih,
    pub provinsi: Vec<Wilayah>,
    pub kabkota: Vec<Wilayah>,
    pub kecamatan: Vec<Wilayah>,
    pub desa: Vec<Wilayah>,
}

/// Pilihan domisili bertingkat (SAN-01, D-60). DPD hanya mendapat provinsi dan kab/kota-nya
/// sendiri, sudah terpilih; Admin memilih dari semua wilayah.
pub struct PilihanWilayah<R> {
    wilayah: R,
}

impl<R: RepositoriWilayah> PilihanWilayah<R> {
    pub fn new(wilayah: R) -> Self {
        Self { wilayah }
    }

    pub async fn jalankan(
        &self,
        terpilih: &Terpilih,
        cakupan: &CakupanWilayah,
    ) -> Result<DaftarPilihan, GalatPenyimpanan> {
        let terpilih = dalam_cakupan(terpilih, cakupan);
        let mut provinsi = self.wilayah.daftar_anak(None).await?;
        let mut kabkota = self.anak(terpilih.provinsi.as_ref()).await?;
        if let CakupanWilayah::Kabkota(kode) = cakupan {
            provinsi.retain(|wilayah| kode.induk().as_ref() == Some(&wilayah.kode));
            kabkota.retain(|wilayah| &wilayah.kode == kode);
        }
        Ok(DaftarPilihan {
            kecamatan: self.anak(terpilih.kabkota.as_ref()).await?,
            desa: self.anak(terpilih.kecamatan.as_ref()).await?,
            terpilih,
            provinsi,
            kabkota,
        })
    }

    async fn anak(&self, induk: Option<&KodeWilayah>) -> Result<Vec<Wilayah>, GalatPenyimpanan> {
        match induk {
            Some(induk) => self.wilayah.daftar_anak(Some(induk)).await,
            None => Ok(Vec::new()),
        }
    }
}

/// Pilihan yang konsisten: setiap tingkat berada di bawah tingkat atasnya, dan kab/kota DPD
/// menggantikan pilihan provinsi dan kab/kota apa pun.
fn dalam_cakupan(terpilih: &Terpilih, cakupan: &CakupanWilayah) -> Terpilih {
    let (provinsi, kabkota) = match cakupan.kode_kabkota() {
        Some(kode) => (kode.induk(), Some(kode.clone())),
        None => (terpilih.provinsi.clone(), terpilih.kabkota.clone()),
    };
    let kabkota = kabkota.filter(|kode| kode.induk().is_some_and(|i| Some(i) == provinsi));
    let kecamatan = terpilih.kecamatan.clone();
    let kecamatan = kecamatan.filter(|kode| kode.induk().is_some_and(|i| Some(i) == kabkota));
    Terpilih {
        provinsi,
        kabkota,
        kecamatan,
    }
}

#[cfg(test)]
#[path = "pilihan_wilayah_tests.rs"]
mod tests;
