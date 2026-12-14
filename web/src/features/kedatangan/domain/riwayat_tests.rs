use std::time::{Duration, SystemTime};

use super::*;

const JAM: u64 = 60 * 60;
const HARI: u64 = 24 * JAM;

fn pada(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
}

fn kedatangan(id: &str, masuk: u64, keluar: Option<u64>) -> KedatanganTercatat {
    KedatanganTercatat {
        id: id.to_owned(),
        waktu_masuk: pada(masuk),
        waktu_keluar: keluar.map(pada),
        nomor_kamar: "A1".to_owned(),
        alasan_keluar_awal: None,
        penitipan_id: None,
        penitipan: None,
    }
}

fn riwayat_tiga() -> RiwayatKedatangan {
    RiwayatKedatangan::baru(vec![
        kedatangan("ketiga", 60 * HARI, None),
        kedatangan("pertama", 0, Some(10 * HARI)),
        kedatangan("kedua", 30 * HARI, Some(40 * HARI)),
    ])
}

mod ked_03_status_dengan_kedatangan_di_sistem {
    use super::*;

    #[test]
    fn kedatangan_di_sistem_ditambahkan_ke_kedatangan_sebelumnya() {
        let riwayat = riwayat_tiga();

        assert_eq!(riwayat.status(Some(5)), StatusKedatangan::Ke(8));
        assert_eq!(riwayat.status(None), StatusKedatangan::Ke(3));
        assert_eq!(riwayat.status(Some(8)), StatusKedatangan::Sering);
    }

    #[test]
    fn tanpa_kedatangan_di_sistem_status_dari_sebelumnya_saja() {
        let riwayat = RiwayatKedatangan::baru(Vec::new());

        assert_eq!(riwayat.status(None), StatusKedatangan::BelumPernah);
        assert_eq!(riwayat.status(Some(9)), StatusKedatangan::Ke(9));
    }

    #[test]
    fn sebelumnya_9_lalu_kedatangan_pertama_di_sistem_ke_10() {
        let riwayat = RiwayatKedatangan::baru(vec![kedatangan("pertama", 0, None)]);

        assert_eq!(riwayat.status(Some(9)), StatusKedatangan::Ke(10));
    }
}

mod san_05_riwayat_kedatangan {
    use super::*;

    #[test]
    fn terbaru_lebih_dulu_dengan_urutan_masing_masing() {
        let riwayat = riwayat_tiga();

        let baris: Vec<_> = riwayat
            .terbaru_dulu(Some(9))
            .into_iter()
            .map(|(urutan, k)| (urutan, k.id.as_str()))
            .collect();

        assert_eq!(
            baris,
            [
                (StatusKedatangan::Sering, "ketiga"),
                (StatusKedatangan::Sering, "kedua"),
                (StatusKedatangan::Ke(10), "pertama"),
            ]
        );
    }

    #[test]
    fn kedatangan_aktif_adalah_yang_belum_keluar() {
        let riwayat = riwayat_tiga();
        let semua_keluar = RiwayatKedatangan::baru(vec![kedatangan("x", 0, Some(HARI))]);

        assert_eq!(riwayat.aktif().map(|k| k.id.as_str()), Some("ketiga"));
        assert_eq!(semua_keluar.aktif(), None);
    }

    #[test]
    fn lama_tinggal_sampai_keluar_atau_sampai_sekarang() {
        let keluar = kedatangan("keluar", 0, Some(3 * HARI + 4 * JAM + 59 * 60));
        let aktif = kedatangan("aktif", 0, None);

        let sekarang = pada(HARI + 2 * JAM);

        assert_eq!(
            keluar.lama_tinggal(sekarang),
            LamaTinggal { hari: 3, jam: 4 }
        );
        assert_eq!(
            aktif.lama_tinggal(sekarang),
            LamaTinggal { hari: 1, jam: 2 }
        );
    }
}
