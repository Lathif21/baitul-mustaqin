use std::time::{Duration, SystemTime};

use super::*;
use crate::bersama::Tanggal;
use crate::features::kamar::domain::{DataKamar, RepositoriKamar};
use crate::features::kamar::memori::RepositoriKamarMemori;
use crate::features::kedatangan::memori_penghuni::PenghuniKamarMemori;
use crate::features::santri::domain::JenisKelamin;

const JAM: u64 = 60 * 60;
/// 2026-12-13 08:00 WIB.
const MASUK: u64 = 1_797_120_000 + JAM;

fn pada(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(detik)
}

fn penghuni(id: &str, masuk: u64, keluar: Option<u64>) -> PenghuniKamar {
    PenghuniKamar {
        kedatangan_id: id.to_owned(),
        santri_id: format!("santri-{id}"),
        nomor_santri: Some("2612133507001".to_owned()),
        nama: "Santri Contoh".to_owned(),
        nama_kabkota: "Kab. Malang".to_owned(),
        waktu_masuk: pada(masuk),
        waktu_keluar: keluar.map(pada),
    }
}

async fn kamar_a01(kamar: &RepositoriKamarMemori) -> String {
    let data = DataKamar {
        nomor: "A-01".to_owned(),
        jenis_kelamin: JenisKelamin::L,
    };
    kamar.buat(&data).await.unwrap()
}

fn kedatangan(kamar_id: &str) -> PenghuniKamarMemori {
    PenghuniKamarMemori {
        kedatangan: vec![
            (
                kamar_id.to_owned(),
                penghuni("keluar", MASUK, Some(MASUK + 2 * JAM)),
            ),
            (kamar_id.to_owned(), penghuni("aktif", MASUK + JAM, None)),
            ("kamar-lain".to_owned(), penghuni("lain", MASUK, None)),
        ],
        ..PenghuniKamarMemori::default()
    }
}

fn ids(riwayat: &RiwayatKamar) -> Vec<String> {
    let penghuni = riwayat.penghuni.as_ref().unwrap();
    penghuni
        .iter()
        .map(|satu| satu.kedatangan_id.clone())
        .collect()
}

mod kmr_02_riwayat_penghuni_kamar {
    use super::*;

    #[tokio::test]
    async fn pada_waktu_tertentu_hanya_kedatangan_aktif_saat_itu() {
        let kamar = RepositoriKamarMemori::default();
        let id = kamar_a01(&kamar).await;
        let kedatangan = kedatangan(&id);
        let lihat = LihatRiwayatKamar::new(&kamar, &kedatangan);

        let pilihan = PilihanRiwayat::PadaWaktu(pada(MASUK + 2 * JAM));
        let riwayat = lihat.jalankan(&id, Ok(pilihan)).await.unwrap();

        assert_eq!(riwayat.kamar.nomor, "A-01");
        assert_eq!(ids(&riwayat), ["aktif"]);
    }

    #[tokio::test]
    async fn rentang_memuat_semua_yang_beririsan_urut_waktu_masuk() {
        let kamar = RepositoriKamarMemori::default();
        let id = kamar_a01(&kamar).await;
        let kedatangan = kedatangan(&id);
        let hari = Tanggal::dari(2026, 12, 13).unwrap();
        let pilihan = PilihanRiwayat::Rentang {
            dari: hari,
            sampai: hari,
        };

        let riwayat = LihatRiwayatKamar::new(&kamar, &kedatangan)
            .jalankan(&id, Ok(pilihan))
            .await
            .unwrap();

        assert_eq!(ids(&riwayat), ["keluar", "aktif"]);
    }

    #[tokio::test]
    async fn pilihan_tidak_sah_menampilkan_kamar_tanpa_membaca_penghuni() {
        let kamar = RepositoriKamarMemori::default();
        let id = kamar_a01(&kamar).await;
        let kedatangan = kedatangan(&id);

        let riwayat = LihatRiwayatKamar::new(&kamar, &kedatangan)
            .jalankan(&id, Err(PilihanTidakSah::IsianTidakTerbaca))
            .await
            .unwrap();

        assert_eq!(
            riwayat.penghuni.unwrap_err(),
            PilihanTidakSah::IsianTidakTerbaca
        );
        assert!(kedatangan.diminta.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn kamar_tak_dikenal_tidak_ditemukan() {
        let kamar = RepositoriKamarMemori::default();
        let kedatangan = PenghuniKamarMemori::default();

        let hasil = LihatRiwayatKamar::new(&kamar, &kedatangan)
            .jalankan("tak-ada", Ok(PilihanRiwayat::PadaWaktu(pada(MASUK))))
            .await;

        assert!(matches!(hasil, Err(GagalSimpanKamar::TidakDitemukan)));
    }
}
