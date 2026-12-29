use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::{AlasanDuplikat, JenisKelamin, RingkasanSantri};
use crate::features::santri::memori_calon_duplikat::CalonDuplikatMemori;

const ADMIN: &str = "admin-1";

fn konteks() -> KonteksAksi {
    let waktu = UNIX_EPOCH + Duration::from_secs(1_796_526_000);
    KonteksAksi::web(waktu, Some(ADMIN.to_owned()))
}

fn santri(id: &str) -> RingkasanSantri {
    RingkasanSantri {
        id: id.to_owned(),
        nomor: None,
        nama: "Contoh".to_owned(),
        jenis_kelamin: JenisKelamin::P,
        tanggal_lahir: None,
        nama_kabkota: None,
    }
}

struct Uji {
    calon: CalonDuplikatMemori,
    log: PencatatMemori,
}

impl Uji {
    fn baru() -> Self {
        let calon = CalonDuplikat {
            id: "calon-1".to_owned(),
            alasan: AlasanDuplikat::Nik,
            santri_a: santri("santri-a"),
            santri_b: santri("santri-b"),
        };
        Self {
            calon: CalonDuplikatMemori::dengan(calon),
            log: PencatatMemori::default(),
        }
    }

    fn putuskan(&self) -> PutuskanCalonDuplikat<&CalonDuplikatMemori, &PencatatMemori> {
        PutuskanCalonDuplikat::new(&self.calon, &self.log)
    }

    async fn gabungkan(&self, calon_id: &str) -> Result<Penggabungan, GagalPutuskanDuplikat> {
        let keputusan = KeputusanGabung {
            calon_id: calon_id.to_owned(),
            dipertahankan: Dipertahankan::SantriB,
        };
        self.putuskan().gabungkan(&keputusan, &konteks()).await
    }
}

mod san_07_gabungkan {
    use super::*;

    #[tokio::test]
    async fn santri_pilihan_dipertahankan_dan_tercatat_di_log() {
        let uji = Uji::baru();

        let gabungan = uji.gabungkan("calon-1").await.unwrap();

        assert_eq!(gabungan.dipertahankan_id, "santri-b");
        assert_eq!(uji.calon.digabung(), vec![(gabungan, ADMIN.to_owned())]);
        let entri = &uji.log.semua()[0];
        assert_eq!(entri.aksi, Aksi::SantriDigabung);
        assert_eq!(entri.entitas, Some(Entitas::santri("santri-b")));
        assert_eq!(entri.alasan.as_deref(), Some("santri-a"));
    }

    #[tokio::test]
    async fn pasangan_yang_sudah_diputuskan_tidak_digabung_lagi() {
        let uji = Uji::baru();
        uji.gabungkan("calon-1").await.unwrap();

        let galat = uji.gabungkan("calon-1").await.unwrap_err();

        assert!(matches!(galat, GagalPutuskanDuplikat::TidakDitemukan));
        assert_eq!(uji.log.semua().len(), 1);
    }
}

mod san_07_bukan_duplikat {
    use super::*;

    #[tokio::test]
    async fn pasangan_ditutup_dan_tercatat_di_log() {
        let uji = Uji::baru();

        uji.putuskan().tolak("calon-1", &konteks()).await.unwrap();

        let pasangan = ("calon-1".to_owned(), ADMIN.to_owned());
        assert_eq!(uji.calon.ditolak(), vec![pasangan]);
        assert_eq!(uji.log.semua()[0].aksi, Aksi::CalonDuplikatDitolak);
    }

    #[tokio::test]
    async fn pasangan_yang_tidak_ada_ditolak() {
        let uji = Uji::baru();

        let galat = uji.putuskan().tolak("lain", &konteks()).await.unwrap_err();

        assert!(matches!(galat, GagalPutuskanDuplikat::TidakDitemukan));
        assert!(uji.log.semua().is_empty());
    }
}
