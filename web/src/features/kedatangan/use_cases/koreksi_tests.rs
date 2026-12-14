use std::time::{Duration, SystemTime};

use super::*;
use crate::features::kedatangan::domain::{KolomKoreksi, PerubahanWaktu};
use crate::features::kedatangan::memori_koreksi::KoreksiMemori;
use crate::features::log::memori::PencatatMemori;

fn menit(n: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_083_200 + n * 60)
}

fn satu_kedatangan() -> KoreksiMemori {
    KoreksiMemori {
        kedatangan: vec![KedatanganUntukKoreksi {
            id: "k-1".to_owned(),
            santri_id: "s-1".to_owned(),
            nama_santri: "Santri Uji".to_owned(),
            nomor_santri: Some("3507260000011".to_owned()),
            waktu_masuk: menit(0),
            waktu_keluar: Some(menit(600)),
        }],
        ..KoreksiMemori::default()
    }
}

fn isian(kedatangan_id: &str, keluar: u64, alasan: &str) -> IsianKoreksi {
    IsianKoreksi {
        kedatangan_id: kedatangan_id.to_owned(),
        waktu: WaktuKedatangan {
            masuk: menit(0),
            keluar: Some(menit(keluar)),
        },
        alasan: alasan.to_owned(),
    }
}

async fn koreksi(
    repositori: &KoreksiMemori,
    log: &PencatatMemori,
    isian: &IsianKoreksi,
) -> Result<String, GagalKoreksiKedatangan> {
    let konteks = KonteksAksi::web(menit(10_000), Some("admin-1".to_owned()));
    KoreksiKedatangan::new(repositori, log, konteks)
        .jalankan(isian)
        .await
}

mod ked_04_koreksi_kedatangan {
    use super::*;

    #[tokio::test]
    async fn koreksi_tersimpan_dengan_alasan_dan_tercatat_di_log() {
        let (repositori, log) = (satu_kedatangan(), PencatatMemori::default());

        let santri = koreksi(&repositori, &log, &isian("k-1", 700, " Jam pos salah. "))
            .await
            .unwrap();

        assert_eq!(santri, "s-1");
        let satu = repositori.tersimpan.lock().unwrap()[0].clone();
        assert_eq!(satu.alasan.teks(), "Jam pos salah.");
        assert_eq!((satu.oleh.as_str(), satu.waktu), ("admin-1", menit(10_000)));
        assert_eq!(
            satu.perubahan,
            [PerubahanWaktu {
                kolom: KolomKoreksi::WaktuKeluar,
                lama: menit(600),
                baru: menit(700),
            }]
        );
        let entri = &log.semua()[0];
        assert_eq!(entri.aksi, Aksi::KedatanganDikoreksi);
        assert_eq!(entri.entitas.as_ref().unwrap().id, "k-1");
    }

    #[tokio::test]
    async fn kedatangan_yang_tidak_ada_ditolak() {
        let (repositori, log) = (satu_kedatangan(), PencatatMemori::default());

        let hasil = koreksi(&repositori, &log, &isian("k-x", 700, "Alasan.")).await;

        assert!(matches!(hasil, Err(GagalKoreksiKedatangan::TidakDitemukan)));
    }

    #[tokio::test]
    async fn alasan_kosong_ditolak_tanpa_menyimpan() {
        let (repositori, log) = (satu_kedatangan(), PencatatMemori::default());

        let hasil = koreksi(&repositori, &log, &isian("k-1", 700, "  ")).await;

        assert_eq!(hasil.unwrap_err().kode(), "alasan_koreksi_kosong");
        assert!(repositori.tersimpan.lock().unwrap().is_empty());
        assert!(log.semua().is_empty());
    }

    #[tokio::test]
    async fn waktu_keluar_sebelum_masuk_ditolak() {
        let (repositori, log) = (satu_kedatangan(), PencatatMemori::default());

        let hasil = koreksi(&repositori, &log, &isian("k-1", 0, "Alasan.")).await;

        assert_eq!(hasil.unwrap_err().kode(), "waktu_keluar_sebelum_masuk");
    }

    #[tokio::test]
    async fn kedatangan_yang_tumpang_tindih_ditolak_tanpa_log() {
        let repositori = KoreksiMemori {
            is_tumpang_tindih: true,
            ..satu_kedatangan()
        };
        let log = PencatatMemori::default();

        let hasil = koreksi(&repositori, &log, &isian("k-1", 700, "Alasan.")).await;

        assert_eq!(hasil.unwrap_err().kode(), "kedatangan_tumpang_tindih");
        assert!(log.semua().is_empty());
    }

    #[tokio::test]
    async fn lihat_koreksi_kedatangan_yang_tidak_ada_kosong() {
        let repositori = satu_kedatangan();

        let hasil = LihatKoreksiKedatangan::new(&repositori)
            .jalankan("k-x")
            .await;

        assert!(hasil.unwrap().is_none());
    }
}
