use super::*;
use crate::bersama::Tanggal;
use crate::features::nik::domain::{DataPembanding, PemilikNik};
use crate::features::nik::memori::PemilikNikMemori;
use crate::features::santri::domain::JenisKelamin;
use crate::features::wilayah::domain::{RepositoriWilayah, Wilayah};
use crate::features::wilayah::memori::RepositoriWilayahMemori;

const NIK_PUTRA: &str = "3507011203990001";

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

struct Uji {
    wilayah: RepositoriWilayahMemori,
    pemilik: PemilikNikMemori,
}

impl Uji {
    async fn baru() -> Self {
        let wilayah = RepositoriWilayahMemori::default();
        let data = [
            ("35", "Jawa Timur"),
            ("3507", "Kab. Malang"),
            ("350701", "Donomulyo"),
        ];
        let data = data.map(|(nilai, nama)| Wilayah {
            kode: kode(nilai),
            nama: nama.to_owned(),
        });
        (&wilayah).simpan_semua(&data).await.unwrap();
        Self {
            wilayah,
            pemilik: PemilikNikMemori::default(),
        }
    }

    async fn validasi(
        &self,
        isian: &IsianNik,
        cakupan: &CakupanWilayah,
    ) -> Result<Nik, GagalValidasiNik> {
        ValidasiNik::new(&self.wilayah, &self.pemilik)
            .jalankan(isian, cakupan)
            .await
    }
}

fn isian(nik: &str, jenis_kelamin: JenisKelamin) -> IsianNik {
    IsianNik {
        nik: nik.to_owned(),
        pembanding: DataPembanding {
            tanggal_lahir: Tanggal::dari(1999, 3, 12).unwrap(),
            jenis_kelamin,
        }
        .into(),
        santri_id: None,
    }
}

fn pemilik(santri_id: &str, kabkota: &str) -> PemilikNik {
    PemilikNik {
        santri_id: santri_id.to_owned(),
        kode_kabkota: kode(kabkota),
    }
}

mod nik_01_validasi_lokal {
    use super::*;

    #[tokio::test]
    async fn menerima_nik_yang_cocok_dengan_wilayah_dan_data_santri() {
        let uji = Uji::baru().await;

        let nik = uji
            .validasi(&isian(NIK_PUTRA, JenisKelamin::L), &CakupanWilayah::Semua)
            .await;

        assert_eq!(nik.unwrap().nilai(), NIK_PUTRA);
    }

    #[tokio::test]
    async fn menolak_nik_yang_bukan_15_atau_16_digit() {
        let uji = Uji::baru().await;

        let hasil = uji
            .validasi(&isian("12345", JenisKelamin::L), &CakupanWilayah::Semua)
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "nik_panjang_tidak_sah");
    }

    #[tokio::test]
    async fn menyebut_kecamatan_yang_tidak_ada_beserta_bagian_lain() {
        let uji = Uji::baru().await;
        let nik = "3507991203990001";

        let hasil = uji
            .validasi(&isian(nik, JenisKelamin::P), &CakupanWilayah::Semua)
            .await;

        let Err(GagalValidasiNik::TidakCocok(bagian)) = hasil else {
            panic!("harus ditolak karena tidak cocok");
        };
        assert_eq!(
            bagian,
            [BagianTidakCocok::Kecamatan, BagianTidakCocok::JenisKelamin]
        );
    }
}

mod nik_02_keunikan {
    use super::*;

    #[tokio::test]
    async fn menolak_nik_milik_santri_lain_dengan_petunjuk_bila_berhak() {
        let uji = Uji::baru().await;
        uji.pemilik
            .daftarkan(NIK_PUTRA, pemilik("santri-1", "3507"));
        let cakupan = CakupanWilayah::Kabkota(kode("3507"));

        let hasil = uji
            .validasi(&isian(NIK_PUTRA, JenisKelamin::L), &cakupan)
            .await;

        let Err(GagalValidasiNik::SudahDipakai { santri_id }) = hasil else {
            panic!("harus ditolak karena sudah dipakai");
        };
        assert_eq!(santri_id.as_deref(), Some("santri-1"));
    }

    #[tokio::test]
    async fn tanpa_petunjuk_bila_pemilik_di_luar_cakupan() {
        let uji = Uji::baru().await;
        uji.pemilik
            .daftarkan(NIK_PUTRA, pemilik("santri-1", "3507"));
        let cakupan = CakupanWilayah::Kabkota(kode("3573"));

        let hasil = uji
            .validasi(&isian(NIK_PUTRA, JenisKelamin::L), &cakupan)
            .await;

        let Err(galat @ GagalValidasiNik::SudahDipakai { santri_id: None }) = hasil else {
            panic!("harus ditolak tanpa petunjuk");
        };
        assert_eq!(galat.kode(), "nik_sudah_dipakai");
    }

    #[tokio::test]
    async fn menerima_nik_milik_santri_yang_sedang_diubah() {
        let uji = Uji::baru().await;
        uji.pemilik
            .daftarkan(NIK_PUTRA, pemilik("santri-1", "3507"));
        let isian = IsianNik {
            santri_id: Some("santri-1".to_owned()),
            ..isian(NIK_PUTRA, JenisKelamin::L)
        };

        let hasil = uji.validasi(&isian, &CakupanWilayah::Semua).await;

        assert!(hasil.is_ok());
    }
}

mod nik_03_tanggal_lahir_tidak_diketahui {
    use super::*;
    use crate::features::nik::domain::LahirDiketahui;

    #[tokio::test]
    async fn bagian_tanggal_lahir_tidak_dicek() {
        let uji = Uji::baru().await;
        let isian = IsianNik {
            pembanding: PembandingSebagian {
                lahir: LahirDiketahui::TidakDiketahui,
                jenis_kelamin: JenisKelamin::L,
            },
            ..isian(NIK_PUTRA, JenisKelamin::L)
        };

        let hasil = uji.validasi(&isian, &CakupanWilayah::Semua).await;

        assert!(hasil.is_ok());
    }
}
