use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::SantriUntukHapus;
use crate::features::santri::memori_hapus_santri::HapusSantriMemori;

const SANTRI: &str = "santri-1";

fn konteks() -> KonteksAksi {
    let waktu = UNIX_EPOCH + Duration::from_secs(1_796_526_000);
    KonteksAksi::web(waktu, Some("admin-1".to_owned()))
}

fn santri(is_kedatangan_aktif: bool) -> SantriUntukHapus {
    SantriUntukHapus {
        is_izin_aktif: false,
        is_kedatangan_aktif,
        is_penitipan_aktif: false,
        foto_path: Some("foto-santri/lama.jpg".to_owned()),
    }
}

async fn hapus(
    santri: &HapusSantriMemori,
    log: &PencatatMemori,
    id: &str,
) -> Result<HasilHapusSantri, GagalHapusSantri> {
    HapusDataPribadi::new(santri, log)
        .jalankan(id, &konteks())
        .await
}

mod d_101_hapus_data_pribadi {
    use super::*;

    #[tokio::test]
    async fn data_dihapus_dan_tercatat_tanpa_isi() {
        let (santri, log) = (
            HapusSantriMemori::dengan_santri(SANTRI, santri(false)),
            PencatatMemori::default(),
        );

        let hasil = hapus(&santri, &log, SANTRI).await.unwrap();

        assert_eq!(santri.dihapus(), vec![SANTRI.to_owned()]);
        assert_eq!(hasil.foto_lama, Some("foto-santri/lama.jpg".to_owned()));
        let log = log.semua();
        assert_eq!(log[0].aksi, Aksi::DataSantriDihapus);
        assert_eq!(log[0].entitas, Some(Entitas::santri(SANTRI)));
    }

    #[tokio::test]
    async fn penolakan_tidak_menghapus_dan_tidak_mencatat() {
        let (santri, log) = (
            HapusSantriMemori::dengan_santri(SANTRI, santri(true)),
            PencatatMemori::default(),
        );

        let galat = hapus(&santri, &log, SANTRI).await.unwrap_err();

        assert!(matches!(
            galat,
            GagalHapusSantri::Ditolak(PenghalangHapus::KedatanganAktif)
        ));
        assert!(santri.dihapus().is_empty());
        assert!(log.semua().is_empty());
    }

    #[tokio::test]
    async fn santri_yang_tidak_ada_ditolak() {
        let (santri, log) = (HapusSantriMemori::default(), PencatatMemori::default());

        let galat = hapus(&santri, &log, SANTRI).await.unwrap_err();

        assert!(matches!(galat, GagalHapusSantri::SantriTidakDitemukan));
    }
}
