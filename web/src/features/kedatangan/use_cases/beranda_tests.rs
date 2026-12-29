use std::time::{Duration, SystemTime};

use super::*;
use crate::features::kedatangan::domain::{KedatanganDiPondok, PeringatanEnamMinggu};
use crate::features::kedatangan::memori_beranda::BerandaKedatanganMemori;
use crate::features::wilayah::domain::KodeWilayah;

const HARI: u64 = 24 * 60 * 60;
/// 2026-12-17 10:00 WIB.
const SEKARANG: u64 = 1_797_476_400;

fn pada(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik)
}

fn di_pondok(santri_id: &str, masuk_hari_lalu: u64) -> KedatanganDiPondok {
    KedatanganDiPondok {
        santri_id: santri_id.to_owned(),
        nomor_santri: Some("3507261201001".to_owned()),
        nama: "Santri Contoh".to_owned(),
        nomor_kamar: "A1".to_owned(),
        waktu_masuk: pada(SEKARANG - masuk_hari_lalu * HARI),
    }
}

fn repositori() -> BerandaKedatanganMemori {
    BerandaKedatanganMemori {
        di_pondok: vec![
            ("3507".to_owned(), di_pondok("baru-masuk", 10)),
            ("3507".to_owned(), di_pondok("besok", 41)),
            ("3578".to_owned(), di_pondok("lewat", 45)),
        ],
    }
}

mod ked_05_peringatan_enam_minggu {
    use super::*;

    #[tokio::test]
    async fn hanya_santri_yang_besok_atau_sudah_enam_minggu_paling_lama_dulu() {
        let repositori = repositori();

        let hasil = LihatPeringatanEnamMinggu::new(&repositori)
            .jalankan(pada(SEKARANG), &CakupanWilayah::Semua)
            .await
            .unwrap();

        let ringkas: Vec<_> = hasil
            .iter()
            .map(|baris| (baris.kedatangan.santri_id.as_str(), baris.peringatan))
            .collect();
        let lewat = PeringatanEnamMinggu::SudahEnamMinggu { lewat_hari: 3 };
        assert_eq!(
            ringkas,
            [("lewat", lewat), ("besok", PeringatanEnamMinggu::Besok)]
        );
    }

    #[tokio::test]
    async fn dibatasi_cakupan_wilayah() {
        let repositori = repositori();
        let dpd = CakupanWilayah::Kabkota(KodeWilayah::dari("3507").unwrap());

        let hasil = LihatPeringatanEnamMinggu::new(&repositori)
            .jalankan(pada(SEKARANG), &dpd)
            .await
            .unwrap();

        assert_eq!(hasil.len(), 1);
        assert_eq!(hasil[0].kedatangan.santri_id, "besok");
    }
}

mod d_68_kedatangan_aktif {
    use super::*;

    #[tokio::test]
    async fn menghitung_santri_di_pondok_dalam_cakupan() {
        let repositori = repositori();
        let dpd = CakupanWilayah::Kabkota(KodeWilayah::dari("3578").unwrap());

        let jumlah = HitungKedatanganAktif::new(&repositori).jalankan(&dpd).await;

        assert_eq!(jumlah.unwrap(), 1);
    }
}
