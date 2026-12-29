use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::bersama::Tanggal;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::log::domain::KonteksAksi;
use crate::features::log::memori::PencatatMemori;
use crate::features::nik::memori::PemilikNikMemori;
use crate::features::santri::domain::JenisKelamin;
use crate::features::santri::memori_lengkapi_nik::LengkapiNikMemori;
use crate::features::wilayah::domain::{KodeWilayah, Wilayah};
use crate::features::wilayah::memori::RepositoriWilayahMemori;

const SANTRI: &str = "santri-1";
/// NIK sintetis laki-laki lahir 12-03-1999 di Donomulyo (350701).
const NIK: &str = "3507011203990001";

fn konteks() -> KonteksAksi {
    let waktu = UNIX_EPOCH + Duration::from_secs(1_796_526_000);
    KonteksAksi::web(waktu, Some("dpd-1".to_owned()))
}

/// Santri data lama: tanpa NIK dan persetujuan; tanggal lahir bila diketahui.
fn santri_lama(tanggal_lahir: Option<Tanggal>) -> SantriUntukNik {
    SantriUntukNik {
        jenis_kelamin: JenisKelamin::L,
        tanggal_lahir,
        is_ber_nik: false,
        is_ada_persetujuan: false,
    }
}

fn isian(nik: &str, is_setuju: bool) -> IsianLengkapiNik {
    IsianLengkapiNik {
        santri_id: SANTRI.to_owned(),
        nik: nik.to_owned(),
        is_setuju,
    }
}

struct Uji {
    santri: LengkapiNikMemori,
    wilayah: RepositoriWilayahMemori,
    pemilik: PemilikNikMemori,
    log: PencatatMemori,
}

impl Uji {
    async fn baru(santri: SantriUntukNik) -> Self {
        let uji = Self {
            santri: LengkapiNikMemori::dengan_santri(SANTRI, santri),
            wilayah: RepositoriWilayahMemori::default(),
            pemilik: PemilikNikMemori::default(),
            log: PencatatMemori::default(),
        };
        let donomulyo = Wilayah {
            kode: KodeWilayah::dari("350701").unwrap(),
            nama: "Donomulyo".to_owned(),
        };
        (&uji.wilayah).simpan_semua(&[donomulyo]).await.unwrap();
        uji
    }

    async fn lengkapi(&self, isian: &IsianLengkapiNik) -> Result<(), GagalLengkapiNik> {
        let port = PortLengkapiNik {
            santri: &self.santri,
            validasi_nik: ValidasiNik::new(&self.wilayah, &self.pemilik),
            log: &self.log,
        };
        let konteks = konteks();
        let pelaku = Pelaku {
            konteks: &konteks,
            cakupan: &CakupanWilayah::Semua,
        };
        LengkapiNik::new(port).jalankan(isian, &pelaku).await
    }
}

fn kode_isian(hasil: Result<(), GagalLengkapiNik>) -> Vec<&'static str> {
    match hasil {
        Err(GagalLengkapiNik::Isian { galat, .. }) => galat.iter().map(|g| g.kode).collect(),
        lain => panic!("bukan galat isian: {lain:?}"),
    }
}

mod nik_03_lengkapi_nik {
    use super::*;

    #[tokio::test]
    async fn nik_dan_persetujuan_tersimpan_lalu_tercatat_di_log() {
        let uji = Uji::baru(santri_lama(None)).await;

        uji.lengkapi(&isian(NIK, true)).await.unwrap();

        let tersimpan = uji.santri.tersimpan(SANTRI);
        assert_eq!(tersimpan.nik.as_deref(), Some(NIK));
        assert_eq!(tersimpan.persetujuan_oleh.as_deref(), Some("dpd-1"));
        assert_eq!(uji.log.semua()[0].aksi, Aksi::NikDilengkapi);
    }

    #[tokio::test]
    async fn tanggal_lahir_yang_diketahui_tetap_dicek() {
        let lahir = Tanggal::dari(2001, 1, 1).ok();
        let uji = Uji::baru(santri_lama(lahir)).await;

        let hasil = uji.lengkapi(&isian(NIK, true)).await;

        assert_eq!(kode_isian(hasil), vec!["nik_tanggal_lahir_tidak_cocok"]);
    }

    #[tokio::test]
    async fn persetujuan_wajib_bila_belum_ada() {
        let uji = Uji::baru(santri_lama(None)).await;

        let hasil = uji.lengkapi(&isian(NIK, false)).await;

        assert_eq!(kode_isian(hasil), vec!["persetujuan_wajib"]);
        assert_eq!(uji.santri.tersimpan(SANTRI).nik, None);
    }

    #[tokio::test]
    async fn persetujuan_yang_sudah_ada_tidak_dicatat_ulang() {
        let santri = SantriUntukNik {
            is_ada_persetujuan: true,
            ..santri_lama(None)
        };
        let uji = Uji::baru(santri).await;

        uji.lengkapi(&isian(NIK, false)).await.unwrap();

        assert_eq!(uji.santri.tersimpan(SANTRI).persetujuan_oleh, None);
    }

    #[tokio::test]
    async fn santri_yang_sudah_ber_nik_ditolak() {
        let santri = SantriUntukNik {
            is_ber_nik: true,
            ..santri_lama(None)
        };
        let uji = Uji::baru(santri).await;

        let hasil = uji.lengkapi(&isian(NIK, true)).await;

        assert!(matches!(hasil, Err(GagalLengkapiNik::SudahBerNik)));
        assert!(uji.log.semua().is_empty());
    }
}
