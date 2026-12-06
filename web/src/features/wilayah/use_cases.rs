mod pilihan_wilayah;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

use super::domain::{Kabkota, KodeWilayah, KodeWilayahTidakValid, RepositoriWilayah, Wilayah};

pub use pilihan_wilayah::{DaftarPilihan, PilihanWilayah, Terpilih};

/// Satu baris data sumber: kode boleh bertitik, nama apa adanya.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisWilayah {
    pub kode: String,
    pub nama: String,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalMuatWilayah {
    #[error(transparent)]
    KodeTidakValid(#[from] KodeWilayahTidakValid),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalMuatWilayah {
    fn kode(&self) -> &'static str {
        match self {
            Self::KodeTidakValid(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Memuat data wilayah Kemendagri (WIL-01). Satu kode salah membatalkan seluruh muatan.
pub struct MuatWilayah<R> {
    repositori: R,
}

impl<R: RepositoriWilayah> MuatWilayah<R> {
    pub fn new(repositori: R) -> Self {
        Self { repositori }
    }

    pub async fn jalankan(
        &self,
        baris: impl IntoIterator<Item = BarisWilayah>,
    ) -> Result<usize, GagalMuatWilayah> {
        let wilayah = baris
            .into_iter()
            .map(|BarisWilayah { kode, nama }| {
                Ok(Wilayah {
                    kode: KodeWilayah::dari(&kode)?,
                    nama,
                })
            })
            .collect::<Result<Vec<_>, KodeWilayahTidakValid>>()?;
        self.repositori.simpan_semua(&wilayah).await?;
        Ok(wilayah.len())
    }
}

/// Pilihan kab/kota untuk formulir, misalnya akun DPD (AUTH-02).
pub struct DaftarKabkota<R> {
    wilayah: R,
}

impl<R: RepositoriWilayah> DaftarKabkota<R> {
    pub fn new(wilayah: R) -> Self {
        Self { wilayah }
    }

    pub async fn jalankan(&self) -> Result<Vec<Kabkota>, GalatPenyimpanan> {
        self.wilayah.daftar_kabkota().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::wilayah::memori::RepositoriWilayahMemori;

    fn baris(kode: &str, nama: &str) -> BarisWilayah {
        BarisWilayah {
            kode: kode.to_owned(),
            nama: nama.to_owned(),
        }
    }

    #[tokio::test]
    async fn wil_01_menyimpan_setiap_baris_dengan_kode_tanpa_titik() {
        let repositori = RepositoriWilayahMemori::default();

        let jumlah = MuatWilayah::new(&repositori)
            .jalankan([
                baris("35", "Jawa Timur"),
                baris("35.17", "Kabupaten Contoh"),
            ])
            .await
            .unwrap();

        let kabupaten = (&repositori)
            .temukan(&KodeWilayah::dari("3517").unwrap())
            .await
            .unwrap();
        assert_eq!(jumlah, 2);
        assert_eq!(kabupaten.unwrap().nama, "Kabupaten Contoh");
    }

    #[tokio::test]
    async fn wil_01_menolak_seluruh_muatan_bila_ada_kode_tidak_valid() {
        let repositori = RepositoriWilayahMemori::default();

        let hasil = MuatWilayah::new(&repositori)
            .jalankan([baris("35", "Jawa Timur"), baris("3x", "Salah")])
            .await;

        assert!(matches!(hasil, Err(GagalMuatWilayah::KodeTidakValid(_))));
        assert_eq!(repositori.jumlah(), 0);
    }
}
