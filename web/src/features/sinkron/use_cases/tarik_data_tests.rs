use std::time::Duration;

use super::*;
use crate::features::sinkron::domain::BarisTarik;
use crate::features::sinkron::memori::SumberTarikMemori;

const ID: &str = "0193a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";

fn sekarang() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000)
}

fn baris(jumlah: usize) -> Vec<BarisTarik> {
    let satu = |urutan: usize| BarisTarik {
        json: format!("{{\"urutan\":{urutan}}}"),
        cursor: Cursor::baru(i64::try_from(urutan).unwrap(), ID),
    };
    (1..=jumlah).map(satu).collect()
}

mod off_03_tarik_data {
    use super::*;

    #[tokio::test]
    async fn halaman_penuh_belum_selesai_dan_cursor_maju_ke_baris_terakhir() {
        let sumber = SumberTarikMemori {
            baris: baris(BATAS_HALAMAN as usize),
            ..SumberTarikMemori::default()
        };

        let halaman = TarikData::new(&sumber, sekarang())
            .halaman(TabelTarik::Santri, None)
            .await
            .unwrap();

        assert!(!halaman.is_selesai);
        assert_eq!(halaman.cursor, Some(Cursor::baru(1000, ID)));
    }

    #[tokio::test]
    async fn halaman_kosong_selesai_dan_cursor_tetap() {
        let sumber = SumberTarikMemori::default();
        let cursor = Cursor::baru(42, ID);

        let halaman = TarikData::new(&sumber, sekarang())
            .halaman(TabelTarik::Izin, Some(cursor.clone()))
            .await
            .unwrap();

        assert!(halaman.is_selesai);
        assert_eq!(halaman.cursor, Some(cursor));
    }

    #[tokio::test]
    async fn baris_yang_baru_berubah_ditahan_sebentar() {
        let sumber = SumberTarikMemori::default();

        TarikData::new(&sumber, sekarang())
            .halaman(TabelTarik::Kamar, None)
            .await
            .unwrap();

        let permintaan = sumber.permintaan.lock().unwrap().clone().unwrap();
        assert_eq!(permintaan.sebelum, sekarang() - JEDA_CURSOR);
        assert_eq!(permintaan.batas, BATAS_HALAMAN);
    }
}
