use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah, Tingkat};

use super::domain::{Dpd, GagalSimpanDpd, RepositoriDpd};

#[derive(Debug, thiserror::Error)]
pub enum GagalBuatDpd {
    #[error("wilayah tidak ditemukan")]
    WilayahTidakDitemukan,
    #[error("wilayah bukan kab/kota")]
    BukanKabkota,
    #[error("DPD untuk kab/kota ini sudah ada")]
    SudahAda,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalBuatDpd {
    fn kode(&self) -> &'static str {
        match self {
            Self::WilayahTidakDitemukan => "wilayah_tidak_ditemukan",
            Self::BukanKabkota => "bukan_kabkota",
            Self::SudahAda => "dpd_sudah_ada",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalSimpanDpd> for GagalBuatDpd {
    fn from(galat: GagalSimpanDpd) -> Self {
        match galat {
            GagalSimpanDpd::SudahAda => Self::SudahAda,
            GagalSimpanDpd::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Admin membuat DPD untuk satu kab/kota, bernama "DPD <nama kab/kota>" (WIL-03, D-48).
pub struct BuatDpd<W, D> {
    wilayah: W,
    dpd: D,
}

impl<W: RepositoriWilayah, D: RepositoriDpd> BuatDpd<W, D> {
    pub fn new(wilayah: W, dpd: D) -> Self {
        Self { wilayah, dpd }
    }

    pub async fn jalankan(&self, kode_kabkota: &KodeWilayah) -> Result<Dpd, GagalBuatDpd> {
        let kabkota = self
            .wilayah
            .temukan(kode_kabkota)
            .await?
            .ok_or(GagalBuatDpd::WilayahTidakDitemukan)?;
        if kode_kabkota.tingkat() != Tingkat::Kabkota {
            return Err(GagalBuatDpd::BukanKabkota);
        }
        if self.dpd.temukan_untuk(kode_kabkota).await?.is_some() {
            return Err(GagalBuatDpd::SudahAda);
        }
        let nama = format!("DPD {}", kabkota.nama);
        Ok(self.dpd.buat(kode_kabkota, &nama).await?)
    }

    /// DPD kab/kota itu, dibuat bila belum ada, misalnya saat Admin membuat akun DPD (D-54).
    pub async fn pastikan(&self, kode_kabkota: &KodeWilayah) -> Result<Dpd, GagalBuatDpd> {
        if let Some(dpd) = self.dpd.temukan_untuk(kode_kabkota).await? {
            return Ok(dpd);
        }
        match self.jalankan(kode_kabkota).await {
            // Dibuat permintaan lain di antara pengecekan dan penyimpanan.
            Err(GagalBuatDpd::SudahAda) => self
                .dpd
                .temukan_untuk(kode_kabkota)
                .await?
                .ok_or(GagalBuatDpd::SudahAda),
            hasil => hasil,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::dpd::memori::RepositoriDpdMemori;
    use crate::features::wilayah::domain::Wilayah;
    use crate::features::wilayah::memori::RepositoriWilayahMemori;

    fn kode(nilai: &str) -> KodeWilayah {
        KodeWilayah::dari(nilai).unwrap()
    }

    async fn wilayah_contoh() -> RepositoriWilayahMemori {
        let repositori = RepositoriWilayahMemori::default();
        let wilayah = [
            ("35", "Jawa Timur"),
            ("3507", "Kabupaten Malang"),
            ("350701", "Donomulyo"),
        ]
        .map(|(nilai, nama)| Wilayah {
            kode: kode(nilai),
            nama: nama.to_owned(),
        });
        (&repositori).simpan_semua(&wilayah).await.unwrap();
        repositori
    }

    #[tokio::test]
    async fn wil_03_membuat_dpd_dengan_nama_bawaan_dari_kabkota() {
        let (wilayah, dpd) = (wilayah_contoh().await, RepositoriDpdMemori::default());

        let dibuat = BuatDpd::new(&wilayah, &dpd)
            .jalankan(&kode("3507"))
            .await
            .unwrap();

        assert_eq!(dibuat.nama, "DPD Kabupaten Malang");
        assert_eq!(dibuat.kode_kabkota, kode("3507"));
    }

    #[tokio::test]
    async fn wil_03_menolak_dpd_kedua_untuk_kabkota_yang_sama() {
        let (wilayah, dpd) = (wilayah_contoh().await, RepositoriDpdMemori::default());
        let buat_dpd = BuatDpd::new(&wilayah, &dpd);
        buat_dpd.jalankan(&kode("3507")).await.unwrap();

        let kedua = buat_dpd.jalankan(&kode("3507")).await;

        assert!(matches!(kedua, Err(GagalBuatDpd::SudahAda)));
        assert_eq!(dpd.jumlah(), 1);
    }

    #[tokio::test]
    async fn wil_03_menolak_wilayah_yang_bukan_kabkota() {
        let (wilayah, dpd) = (wilayah_contoh().await, RepositoriDpdMemori::default());

        for nilai in ["35", "350701"] {
            let hasil = BuatDpd::new(&wilayah, &dpd).jalankan(&kode(nilai)).await;
            assert!(matches!(hasil, Err(GagalBuatDpd::BukanKabkota)), "{nilai}");
        }
    }

    #[tokio::test]
    async fn wil_03_menolak_kabkota_yang_tidak_ada_di_data_wilayah() {
        let (wilayah, dpd) = (wilayah_contoh().await, RepositoriDpdMemori::default());

        let hasil = BuatDpd::new(&wilayah, &dpd).jalankan(&kode("3599")).await;

        assert!(matches!(hasil, Err(GagalBuatDpd::WilayahTidakDitemukan)));
    }

    #[tokio::test]
    async fn auth_02_memakai_dpd_yang_sudah_ada_atau_membuatnya() {
        let (wilayah, dpd) = (wilayah_contoh().await, RepositoriDpdMemori::default());
        let buat_dpd = BuatDpd::new(&wilayah, &dpd);

        let pertama = buat_dpd.pastikan(&kode("3507")).await.unwrap();
        let kedua = buat_dpd.pastikan(&kode("3507")).await.unwrap();

        assert_eq!(pertama, kedua);
        assert_eq!(dpd.jumlah(), 1);
    }

    #[test]
    fn wil_03_memberi_kode_kesalahan_yang_stabil() {
        assert_eq!(GagalBuatDpd::SudahAda.kode(), "dpd_sudah_ada");
        assert_eq!(GagalBuatDpd::BukanKabkota.kode(), "bukan_kabkota");
        assert_eq!(
            GagalBuatDpd::WilayahTidakDitemukan.kode(),
            "wilayah_tidak_ditemukan"
        );
    }
}
