use std::time::{Duration, SystemTime};

use super::*;
use crate::features::log::memori::PencatatMemori;
use crate::features::penitipan::memori_kejadian::KejadianMemori;

fn waktu(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_083_200 + detik)
}

fn satu_penitipan() -> KejadianMemori {
    KejadianMemori {
        penitipan: vec![PenitipanUntukKejadian {
            id: "p-1".to_owned(),
            santri_id: "s-1".to_owned(),
            nama_santri: "Santri Uji".to_owned(),
            nomor_santri: None,
            kode_loker: "PA-001".to_owned(),
            dititipkan_at: waktu(0),
            diambil_at: Some(waktu(600)),
        }],
        ..KejadianMemori::default()
    }
}

async fn catat(
    repositori: &KejadianMemori,
    log: &PencatatMemori,
    isian: (&str, &str),
) -> Result<(), GagalCatatKejadian> {
    let (penitipan_id, keterangan) = isian;
    let isian = IsianKejadian {
        penitipan_id: penitipan_id.to_owned(),
        jenis: JenisKejadian::Rusak,
        keterangan: keterangan.to_owned(),
    };
    let konteks = KonteksAksi::web(waktu(1_000), Some("admin-1".to_owned()));
    CatatKejadianPenitipan::new(repositori, log, konteks)
        .jalankan(&isian)
        .await
}

mod ttp_04_catat_kejadian_penitipan {
    use super::*;

    #[tokio::test]
    async fn kejadian_penitipan_yang_sudah_diambil_tersimpan_dan_tercatat_di_log() {
        let (repositori, log) = (satu_penitipan(), PencatatMemori::default());

        catat(&repositori, &log, ("p-1", " Layar retak. "))
            .await
            .unwrap();

        let tersimpan = repositori.tersimpan.lock().unwrap().clone();
        assert_eq!(tersimpan.len(), 1);
        assert_eq!(tersimpan[0].jenis, JenisKejadian::Rusak);
        assert_eq!(tersimpan[0].keterangan.teks(), "Layar retak.");
        assert_eq!(
            (tersimpan[0].oleh.as_str(), tersimpan[0].waktu),
            ("admin-1", waktu(1_000))
        );
        let entri = &log.semua()[0];
        assert_eq!(entri.aksi, Aksi::KejadianPenitipanDicatat);
        assert_eq!(entri.entitas.as_ref().unwrap().id, "p-1");
    }

    #[tokio::test]
    async fn penitipan_yang_tidak_ada_ditolak() {
        let (repositori, log) = (satu_penitipan(), PencatatMemori::default());

        let hasil = catat(&repositori, &log, ("p-x", "Hilang.")).await;

        assert!(matches!(hasil, Err(GagalCatatKejadian::TidakDitemukan)));
    }

    #[tokio::test]
    async fn keterangan_kosong_ditolak_tanpa_log() {
        let (repositori, log) = (satu_penitipan(), PencatatMemori::default());

        let hasil = catat(&repositori, &log, ("p-1", "  ")).await;

        assert_eq!(hasil.unwrap_err().kode(), "keterangan_kejadian_kosong");
        assert!(repositori.tersimpan.lock().unwrap().is_empty());
        assert!(log.semua().is_empty());
    }
}
