use super::*;
use crate::features::impor::memori_pencocokan::PencocokanMemori;
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah, Wilayah};
use crate::features::wilayah::memori::RepositoriWilayahMemori;

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

async fn wilayah_uji() -> RepositoriWilayahMemori {
    let wilayah = RepositoriWilayahMemori::default();
    let satu = |kode_wilayah: &str, nama: &str| Wilayah {
        kode: kode(kode_wilayah),
        nama: nama.to_owned(),
    };
    let semua = [
        satu("35", "Jawa Timur"),
        satu("3507", "Kabupaten Malang"),
        satu("3573", "Kota Malang"),
        satu("3579", "Kota Batu"),
    ];
    (&wilayah).simpan_semua(&semua).await.unwrap();
    wilayah
}

mod imp_03_cocokkan_kabkota {
    use super::*;

    #[tokio::test]
    async fn kecocokan_pasti_diterapkan_dan_sisanya_masuk_antrean() {
        let wilayah = wilayah_uji().await;
        let pencocokan = PencocokanMemori::dengan_batch("batch-1", &["KOTA BATU", "KAB MALNG"]);
        CocokkanKabkota::new(&pencocokan, &wilayah)
            .jalankan("batch-1")
            .await
            .unwrap();
        let batu = pencocokan.untuk("KOTA BATU").unwrap();
        assert_eq!(batu.kabkota.map(|k| k.kode), Some(kode("3579")));
        assert!(batu.is_otomatis);
        assert_eq!(pencocokan.untuk("KAB MALNG").unwrap().kabkota, None);
    }

    #[tokio::test]
    async fn keputusan_yang_sudah_ada_tidak_diubah() {
        let wilayah = wilayah_uji().await;
        let pencocokan = PencocokanMemori::dengan_batch("batch-1", &["MALANG"]);
        (&pencocokan).simpan_otomatis("MALANG", None).await.unwrap();
        CocokkanKabkota::new(&pencocokan, &wilayah)
            .jalankan("batch-1")
            .await
            .unwrap();
        assert_eq!(pencocokan.untuk("MALANG").unwrap().kabkota, None);
    }
}

mod imp_03_putuskan_manual {
    use super::*;
    use crate::features::impor::domain::KeputusanAdmin;

    fn keputusan(id: &str, kode_kabkota: &str) -> KeputusanAdmin {
        KeputusanAdmin {
            id: id.to_owned(),
            kode: kode(kode_kabkota),
            oleh: "admin-1".to_owned(),
        }
    }

    async fn antrean() -> (PencocokanMemori, String) {
        let pencocokan = PencocokanMemori::default();
        (&pencocokan)
            .simpan_otomatis("KAB MALNG", None)
            .await
            .unwrap();
        let id = pencocokan.untuk("KAB MALNG").unwrap().id;
        (pencocokan, id)
    }

    #[tokio::test]
    async fn admin_memilih_kab_kota_untuk_satu_teks() {
        let wilayah = wilayah_uji().await;
        let (pencocokan, id) = antrean().await;
        PutuskanPencocokan::new(&pencocokan, &wilayah)
            .jalankan(&keputusan(&id, "3507"))
            .await
            .unwrap();
        let hasil = pencocokan.untuk("KAB MALNG").unwrap();
        assert_eq!(hasil.kabkota.map(|k| k.kode), Some(kode("3507")));
        assert!(!hasil.is_otomatis);
    }

    #[tokio::test]
    async fn kode_yang_bukan_kab_kota_ditolak() {
        let wilayah = wilayah_uji().await;
        let (pencocokan, id) = antrean().await;
        let putuskan = PutuskanPencocokan::new(&pencocokan, &wilayah);
        let galat = putuskan.jalankan(&keputusan(&id, "35")).await;
        assert!(matches!(galat, Err(GagalPencocokan::KabkotaTidakDikenal)));
        let galat = putuskan.jalankan(&keputusan("lain", "3507")).await;
        assert!(matches!(galat, Err(GagalPencocokan::TidakDitemukan)));
    }

    #[tokio::test]
    async fn halaman_menyertakan_saran_terdekat_dan_semua_kab_kota() {
        let wilayah = wilayah_uji().await;
        let (pencocokan, id) = antrean().await;
        let halaman = LihatPencocokan::new(&pencocokan, &wilayah)
            .jalankan(&id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(halaman.saran[0].nama, "Kabupaten Malang");
        assert_eq!(halaman.semua_kabkota.len(), 3);
    }
}
