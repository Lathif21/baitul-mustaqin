use std::time::{Duration, SystemTime};

use super::*;
use crate::features::kamar::memori::RepositoriKamarMemori;
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::JenisKelamin;

#[derive(Default)]
struct Uji {
    kamar: RepositoriKamarMemori,
    log: PencatatMemori,
}

impl Uji {
    fn kelola(&self) -> KelolaKamar<&RepositoriKamarMemori, &PencatatMemori> {
        let waktu = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let konteks = KonteksAksi::web(waktu, Some("admin-1".to_owned()));
        KelolaKamar::new(&self.kamar, &self.log, konteks)
    }

    async fn kamar(&self, id: &str) -> RingkasanKamar {
        LihatKamar::new(&self.kamar).temukan(id).await.unwrap()
    }

    fn aksi_log(&self) -> Vec<Aksi> {
        self.log.semua().iter().map(|entri| entri.aksi).collect()
    }
}

fn kamar(nomor: &str, jenis_kelamin: JenisKelamin) -> DataKamar {
    DataKamar {
        nomor: nomor.to_owned(),
        jenis_kelamin,
    }
}

mod kmr_01_master_kamar {
    use super::*;

    #[tokio::test]
    async fn kamar_baru_aktif_dan_tercatat_di_log() {
        let uji = Uji::default();

        let id = uji
            .kelola()
            .buat(&kamar("A1", JenisKelamin::L))
            .await
            .unwrap();

        assert!(uji.kamar(&id).await.is_aktif);
        assert_eq!(uji.aksi_log(), vec![Aksi::KamarDibuat]);
    }

    #[tokio::test]
    async fn nomor_kamar_yang_sama_ditolak_tanpa_membedakan_huruf() {
        let uji = Uji::default();
        uji.kelola()
            .buat(&kamar("A1", JenisKelamin::L))
            .await
            .unwrap();

        let hasil = uji.kelola().buat(&kamar("a1", JenisKelamin::P)).await;

        assert!(matches!(hasil, Err(GagalSimpanKamar::NomorSudahAda)));
        assert_eq!(uji.aksi_log().len(), 1);
    }

    #[tokio::test]
    async fn mengubah_nomor_dan_jenis_kelamin_kamar() {
        let uji = Uji::default();
        let id = uji
            .kelola()
            .buat(&kamar("A1", JenisKelamin::L))
            .await
            .unwrap();

        uji.kelola()
            .ubah(&id, &kamar("B2", JenisKelamin::P))
            .await
            .unwrap();

        let tersimpan = uji.kamar(&id).await;
        assert_eq!(
            (tersimpan.nomor.as_str(), tersimpan.jenis_kelamin),
            ("B2", JenisKelamin::P)
        );
        assert_eq!(uji.aksi_log()[1], Aksi::KamarDiubah);
    }

    #[tokio::test]
    async fn menonaktifkan_lalu_mengaktifkan_kamar() {
        let uji = Uji::default();
        let id = uji
            .kelola()
            .buat(&kamar("A1", JenisKelamin::L))
            .await
            .unwrap();

        uji.kelola().nonaktifkan(&id).await.unwrap();
        assert!(!uji.kamar(&id).await.is_aktif);
        uji.kelola().aktifkan(&id).await.unwrap();

        assert!(uji.kamar(&id).await.is_aktif);
        assert_eq!(
            uji.aksi_log()[1..],
            [Aksi::KamarDinonaktifkan, Aksi::KamarDiaktifkan]
        );
    }

    #[tokio::test]
    async fn kamar_yang_tidak_ada_tidak_ditemukan_dan_tidak_dicatat() {
        let uji = Uji::default();

        let hasil = uji.kelola().nonaktifkan("kamar-karangan").await;

        assert!(matches!(hasil, Err(GagalSimpanKamar::TidakDitemukan)));
        assert!(uji.aksi_log().is_empty());
    }
}
