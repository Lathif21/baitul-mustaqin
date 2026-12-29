use std::time::SystemTime;

use super::*;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::kartu::domain::{AlamatKartu, AlasanTidakBisaCetak, IsiKartu};
use crate::features::kartu::memori::RepositoriKartuMemori;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::JenisKelamin;

const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";

fn kartu(is_ada_foto: bool) -> IsiKartu {
    IsiKartu {
        santri_id: SANTRI.to_owned(),
        nomor: Some("2612133507001".to_owned()),
        nama: "Santri Uji".to_owned(),
        jenis_kelamin: JenisKelamin::P,
        tempat_lahir: None,
        tanggal_lahir: None,
        pekerjaan: None,
        alamat: AlamatKartu::default(),
        is_ada_foto,
    }
}

fn repositori(is_ada_foto: bool) -> RepositoriKartuMemori {
    RepositoriKartuMemori {
        kartu: vec![kartu(is_ada_foto)],
    }
}

fn konteks() -> KonteksAksi {
    KonteksAksi::web(SystemTime::UNIX_EPOCH, Some("admin-1".to_owned()))
}

mod krt_01_lihat_kartu {
    use super::*;

    #[tokio::test]
    async fn menampilkan_isi_kartu_santri() {
        let repo = repositori(true);

        let isi = LihatKartu::new(&repo)
            .jalankan(SANTRI, &CakupanWilayah::Semua)
            .await
            .unwrap();

        assert_eq!(isi.nomor.as_deref(), Some("2612133507001"));
    }

    #[tokio::test]
    async fn santri_yang_tidak_ada_tidak_ditemukan() {
        let repo = RepositoriKartuMemori::default();

        let hasil = LihatKartu::new(&repo)
            .jalankan(SANTRI, &CakupanWilayah::Semua)
            .await;

        assert!(matches!(hasil, Err(GagalKartu::SantriTidakDitemukan)));
    }
}

mod krt_01_cetak_kartu {
    use super::*;

    #[tokio::test]
    async fn mencatat_kartu_dicetak_dengan_id_santri_saja() {
        let (repo, log) = (repositori(true), PencatatMemori::default());

        CatatCetakKartu::new(&repo, &log, konteks())
            .jalankan(SANTRI, &CakupanWilayah::Semua)
            .await
            .unwrap();

        let entri = log.semua();
        assert_eq!(entri.len(), 1);
        assert_eq!(entri[0].aksi, Aksi::KartuDicetak);
        assert_eq!(entri[0].entitas, Some(Entitas::santri(SANTRI)));
        assert_eq!(entri[0].alasan, None);
    }

    #[tokio::test]
    async fn kartu_tanpa_foto_ditolak_dan_tidak_dicatat() {
        let (repo, log) = (repositori(false), PencatatMemori::default());

        let hasil = CatatCetakKartu::new(&repo, &log, konteks())
            .jalankan(SANTRI, &CakupanWilayah::Semua)
            .await;

        let alasan = vec![AlasanTidakBisaCetak::FotoBelumAda];
        assert!(matches!(hasil, Err(GagalKartu::TidakBisaCetak(isi)) if isi == alasan));
        assert!(log.semua().is_empty());
    }

    #[tokio::test]
    async fn santri_yang_tidak_ada_tidak_dicatat() {
        let (repo, log) = (RepositoriKartuMemori::default(), PencatatMemori::default());

        let hasil = CatatCetakKartu::new(&repo, &log, konteks())
            .jalankan(SANTRI, &CakupanWilayah::Semua)
            .await;

        assert!(matches!(hasil, Err(GagalKartu::SantriTidakDitemukan)));
        assert!(log.semua().is_empty());
    }
}
