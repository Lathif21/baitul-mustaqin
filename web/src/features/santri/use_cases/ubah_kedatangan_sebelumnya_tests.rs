use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::memori_kedatangan::{KedatanganSebelumnyaMemori, KedatanganTersimpan};

const SANTRI: &str = "santri-1";

fn konteks() -> KonteksAksi {
    let waktu = UNIX_EPOCH + Duration::from_secs(1_796_526_000);
    KonteksAksi::web(waktu, Some("admin-1".to_owned()))
}

struct Uji {
    kedatangan: KedatanganSebelumnyaMemori,
    log: PencatatMemori,
}

impl Uji {
    /// Santri hasil impor: jumlah belum diisi dan ditandai perlu dicek (IMP-05).
    fn baru() -> Self {
        let tersimpan = KedatanganTersimpan {
            jumlah: None,
            is_perlu_cek: true,
        };
        Self {
            kedatangan: KedatanganSebelumnyaMemori::dengan_santri(SANTRI, tersimpan),
            log: PencatatMemori::default(),
        }
    }

    async fn ubah(&self, santri_id: &str, jumlah: Option<u32>) -> Result<(), GagalUbahKedatangan> {
        UbahKedatanganSebelumnya::new(&self.kedatangan, &self.log)
            .jalankan(
                &IsianKedatangan {
                    santri_id: santri_id.to_owned(),
                    jumlah,
                },
                &konteks(),
            )
            .await
    }
}

mod san_06_ubah_kedatangan_sebelumnya {
    use super::*;

    #[tokio::test]
    async fn menyimpan_jumlah_dan_menghapus_tanda_perlu_cek() {
        let uji = Uji::baru();
        uji.ubah(SANTRI, Some(9)).await.unwrap();
        let tersimpan = uji.kedatangan.tersimpan(SANTRI).unwrap();
        assert_eq!(tersimpan.jumlah, Some(9));
        assert!(!tersimpan.is_perlu_cek);
    }

    #[tokio::test]
    async fn isian_kosong_kembali_belum_diisi() {
        let uji = Uji::baru();
        uji.ubah(SANTRI, Some(3)).await.unwrap();
        uji.ubah(SANTRI, None).await.unwrap();
        assert_eq!(uji.kedatangan.tersimpan(SANTRI).unwrap().jumlah, None);
    }

    #[tokio::test]
    async fn mencatat_log_dengan_id_santri_saja() {
        let uji = Uji::baru();
        uji.ubah(SANTRI, Some(9)).await.unwrap();
        let entri = uji.log.semua();
        assert_eq!(entri.len(), 1);
        assert_eq!(entri[0].aksi, Aksi::KedatanganSebelumnyaDiubah);
        assert_eq!(entri[0].entitas, Some(Entitas::santri(SANTRI)));
        assert_eq!(entri[0].alasan, None);
    }

    #[tokio::test]
    async fn santri_yang_tidak_ada_ditolak_tanpa_log() {
        let uji = Uji::baru();
        let galat = uji.ubah("santri-lain", Some(1)).await.unwrap_err();
        assert!(matches!(galat, GagalUbahKedatangan::SantriTidakDitemukan));
        assert!(uji.log.semua().is_empty());
    }
}
