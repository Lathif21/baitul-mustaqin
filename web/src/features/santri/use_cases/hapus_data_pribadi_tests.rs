use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::{KunciSantriLama, SantriUntukHapus, isi_sidik};
use crate::features::santri::memori_hapus_santri::HapusSantriMemori;
use crate::features::santri::memori_kunci_dihapus::KunciDihapusMemori;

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
        kunci: kunci(),
    }
}

fn kunci() -> KunciSantriLama {
    KunciSantriLama::dari(Some("A-17"), "Santri Uji", None)
}

/// Port palsu satu use case hapus data pribadi.
#[derive(Default)]
struct Palsu {
    santri: HapusSantriMemori,
    kunci: KunciDihapusMemori,
    log: PencatatMemori,
}

impl Palsu {
    fn dengan_santri(santri: SantriUntukHapus) -> Self {
        Self {
            santri: HapusSantriMemori::dengan_santri(SANTRI, santri),
            ..Self::default()
        }
    }

    async fn hapus(&self, id: &str) -> Result<HasilHapusSantri, GagalHapusSantri> {
        HapusDataPribadi::new(&self.santri, &self.kunci, &self.log)
            .jalankan(id, &konteks())
            .await
    }
}

mod d_101_hapus_data_pribadi {
    use super::*;

    #[tokio::test]
    async fn data_dihapus_dan_tercatat_tanpa_isi() {
        let palsu = Palsu::dengan_santri(santri(false));

        let hasil = palsu.hapus(SANTRI).await.unwrap();

        assert_eq!(palsu.santri.dihapus(), vec![SANTRI.to_owned()]);
        assert_eq!(hasil.foto_lama, Some("foto-santri/lama.jpg".to_owned()));
        let log = palsu.log.semua();
        assert_eq!(log[0].aksi, Aksi::DataSantriDihapus);
        assert_eq!(log[0].entitas, Some(Entitas::santri(SANTRI)));
    }

    #[tokio::test]
    async fn penolakan_tidak_menghapus_dan_tidak_mencatat() {
        let palsu = Palsu::dengan_santri(santri(true));

        let galat = palsu.hapus(SANTRI).await.unwrap_err();

        assert!(matches!(
            galat,
            GagalHapusSantri::Ditolak(PenghalangHapus::KedatanganAktif)
        ));
        assert!(palsu.santri.dihapus().is_empty());
        assert!(palsu.log.semua().is_empty());
    }

    #[tokio::test]
    async fn santri_yang_tidak_ada_ditolak() {
        let palsu = Palsu::default();

        let galat = palsu.hapus(SANTRI).await.unwrap_err();

        assert!(matches!(galat, GagalHapusSantri::SantriTidakDitemukan));
    }
}

mod d_103_kunci_santri_dihapus {
    use super::*;

    #[tokio::test]
    async fn kunci_impor_disimpan_saat_data_dihapus() {
        let palsu = Palsu::dengan_santri(santri(false));

        palsu.hapus(SANTRI).await.unwrap();

        assert_eq!(palsu.kunci.semua(), [isi_sidik(&kunci())]);
    }

    #[tokio::test]
    async fn penolakan_tidak_menyimpan_kunci() {
        let palsu = Palsu::dengan_santri(santri(true));

        palsu.hapus(SANTRI).await.unwrap_err();

        assert!(palsu.kunci.semua().is_empty());
    }
}
