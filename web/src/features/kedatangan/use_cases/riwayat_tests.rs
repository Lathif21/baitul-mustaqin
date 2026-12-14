use std::time::{Duration, SystemTime};

use super::*;
use crate::features::kedatangan::domain::KedatanganTercatat;
use crate::features::kedatangan::memori::RiwayatKedatanganMemori;
use crate::features::wilayah::domain::KodeWilayah;

fn kedatangan(id: &str, masuk: u64) -> KedatanganTercatat {
    KedatanganTercatat {
        id: id.to_owned(),
        waktu_masuk: SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + masuk),
        waktu_keluar: None,
        nomor_kamar: "A1".to_owned(),
        alasan_keluar_awal: None,
        penitipan_id: None,
        penitipan: None,
    }
}

fn dpd(kode: &str) -> CakupanWilayah {
    CakupanWilayah::Kabkota(KodeWilayah::dari(kode).unwrap())
}

fn repositori() -> RiwayatKedatanganMemori {
    RiwayatKedatanganMemori {
        kedatangan: vec![
            (
                "santri-1".to_owned(),
                "3507".to_owned(),
                kedatangan("kedua", 100),
            ),
            (
                "santri-1".to_owned(),
                "3507".to_owned(),
                kedatangan("pertama", 0),
            ),
            (
                "santri-2".to_owned(),
                "3507".to_owned(),
                kedatangan("lain", 50),
            ),
        ],
    }
}

mod san_05_riwayat_kedatangan_santri {
    use super::*;

    #[tokio::test]
    async fn memuat_kedatangan_santri_itu_saja_urut_waktu_masuk() {
        let repositori = repositori();

        let riwayat = LihatRiwayatKedatangan::new(&repositori)
            .jalankan("santri-1", &CakupanWilayah::Semua)
            .await
            .unwrap();

        let urutan: Vec<_> = riwayat
            .terbaru_dulu(None)
            .into_iter()
            .map(|(_, k)| k.id.clone())
            .collect();
        assert_eq!(urutan, ["kedua", "pertama"]);
    }

    #[tokio::test]
    async fn auth_03_santri_di_luar_wilayah_dpd_tanpa_kedatangan_terlihat() {
        let repositori = repositori();

        let riwayat = LihatRiwayatKedatangan::new(&repositori)
            .jalankan("santri-1", &dpd("3573"))
            .await
            .unwrap();

        assert_eq!(riwayat, RiwayatKedatangan::default());
    }
}
