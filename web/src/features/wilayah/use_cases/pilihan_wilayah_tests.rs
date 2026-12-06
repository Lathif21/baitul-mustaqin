use super::*;
use crate::features::wilayah::memori::RepositoriWilayahMemori;

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

async fn repositori() -> RepositoriWilayahMemori {
    let repositori = RepositoriWilayahMemori::default();
    let data = [
        ("35", "Jawa Timur"),
        ("33", "Jawa Tengah"),
        ("3507", "Kab. Malang"),
        ("3573", "Kota Malang"),
        ("350701", "Donomulyo"),
        ("3507012001", "Tulungrejo"),
    ];
    let data = data.map(|(nilai, nama)| Wilayah {
        kode: kode(nilai),
        nama: nama.to_owned(),
    });
    (&repositori).simpan_semua(&data).await.unwrap();
    repositori
}

fn nama(wilayah: &[Wilayah]) -> Vec<&str> {
    wilayah.iter().map(|satu| satu.nama.as_str()).collect()
}

mod san_01_pilihan_domisili {
    use super::*;

    #[tokio::test]
    async fn admin_memilih_bertingkat_dari_semua_wilayah() {
        let repositori = repositori().await;
        let terpilih = Terpilih {
            provinsi: Some(kode("35")),
            kabkota: Some(kode("3507")),
            kecamatan: Some(kode("350701")),
        };

        let pilihan = PilihanWilayah::new(&repositori)
            .jalankan(&terpilih, &CakupanWilayah::Semua)
            .await
            .unwrap();

        assert_eq!(nama(&pilihan.provinsi), ["Jawa Tengah", "Jawa Timur"]);
        assert_eq!(nama(&pilihan.kabkota), ["Kab. Malang", "Kota Malang"]);
        assert_eq!(nama(&pilihan.kecamatan), ["Donomulyo"]);
        assert_eq!(nama(&pilihan.desa), ["Tulungrejo"]);
    }

    #[tokio::test]
    async fn pilihan_yang_tidak_bertingkat_diabaikan() {
        let repositori = repositori().await;
        let terpilih = Terpilih {
            provinsi: Some(kode("33")),
            kabkota: Some(kode("3507")),
            kecamatan: Some(kode("350701")),
        };

        let pilihan = PilihanWilayah::new(&repositori)
            .jalankan(&terpilih, &CakupanWilayah::Semua)
            .await
            .unwrap();

        assert_eq!(pilihan.terpilih.kabkota, None);
        assert!(pilihan.kecamatan.is_empty() && pilihan.desa.is_empty());
    }

    #[tokio::test]
    async fn dpd_hanya_mendapat_provinsi_dan_kabkota_sendiri() {
        let repositori = repositori().await;
        let cakupan = CakupanWilayah::Kabkota(kode("3507"));

        let pilihan = PilihanWilayah::new(&repositori)
            .jalankan(&Terpilih::default(), &cakupan)
            .await
            .unwrap();

        assert_eq!(nama(&pilihan.provinsi), ["Jawa Timur"]);
        assert_eq!(nama(&pilihan.kabkota), ["Kab. Malang"]);
        assert_eq!(pilihan.terpilih.kabkota, Some(kode("3507")));
        assert_eq!(nama(&pilihan.kecamatan), ["Donomulyo"]);
    }
}
