use std::time::{Duration, UNIX_EPOCH};

use super::*;
use crate::bersama::Tanggal;
use crate::features::log::domain::{Aksi, Entitas, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::{JenisKelamin, SantriUntukUbah};
use crate::features::santri::memori::PenyimpanFotoMemori;
use crate::features::santri::memori_ubah_santri::UbahSantriMemori;

const SANTRI: &str = "santri-1";

fn konteks() -> KonteksAksi {
    let waktu = UNIX_EPOCH + Duration::from_secs(1_796_526_000);
    KonteksAksi::web(waktu, Some("admin-1".to_owned()))
}

fn santri() -> SantriUntukUbah {
    SantriUntukUbah {
        jenis_kelamin: JenisKelamin::L,
        nik: None,
        is_kedatangan_aktif: false,
        foto_path: Some("foto-santri/lama.jpg".to_owned()),
    }
}

/// Header PNG 3:4 minimal: tanda tangan, panjang chunk, "IHDR", lebar, tinggi.
fn png_3_4() -> Vec<u8> {
    let mut isi = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    isi.extend_from_slice(b"IHDR");
    isi.extend_from_slice(&600_u32.to_be_bytes());
    isi.extend_from_slice(&800_u32.to_be_bytes());
    isi
}

fn isian(nama: &str, foto: Option<Vec<u8>>) -> IsianUbahSantri {
    IsianUbahSantri {
        santri_id: SANTRI.to_owned(),
        data: DataSantriDiubah {
            nama: nama.to_owned(),
            jenis_kelamin: JenisKelamin::L,
            tempat_lahir: "Malang".to_owned(),
            tanggal_lahir: Tanggal::dari(1999, 3, 12).unwrap(),
            pekerjaan: None,
            no_hp: "081234567890".to_owned(),
            email: None,
            foto,
        },
    }
}

struct Uji {
    santri: UbahSantriMemori,
    foto: PenyimpanFotoMemori,
    log: PencatatMemori,
}

impl Uji {
    fn baru() -> Self {
        Self {
            santri: UbahSantriMemori::dengan_santri(SANTRI, santri()),
            foto: PenyimpanFotoMemori::default(),
            log: PencatatMemori::default(),
        }
    }

    async fn ubah(&self, isian: &IsianUbahSantri) -> Result<HasilUbahSantri, GagalUbahSantri> {
        let port = PortUbahSantri {
            santri: &self.santri,
            foto: &self.foto,
            log: &self.log,
        };
        UbahDataSantri::new(port).jalankan(isian, &konteks()).await
    }
}

mod d_100_ubah_data_santri {
    use super::*;

    #[tokio::test]
    async fn data_tersimpan_dan_tercatat_tanpa_isi() {
        let uji = Uji::baru();

        let hasil = uji.ubah(&isian(" Ahmad Baru ", None)).await.unwrap();

        assert_eq!(uji.santri.tersimpan(SANTRI).unwrap().nama, "Ahmad Baru");
        assert_eq!(hasil.foto_lama, None);
        let log = uji.log.semua();
        assert_eq!(log[0].aksi, Aksi::SantriDiubah);
        assert_eq!(log[0].entitas, Some(Entitas::santri(SANTRI)));
    }

    #[tokio::test]
    async fn foto_baru_disimpan_dan_foto_lama_dikembalikan_untuk_dihapus() {
        let uji = Uji::baru();

        let hasil = uji.ubah(&isian("Ahmad", Some(png_3_4()))).await.unwrap();

        let tersimpan = uji.santri.tersimpan(SANTRI).unwrap();
        assert_eq!(tersimpan.foto_path, Some("foto-santri/1.jpg".to_owned()));
        assert_eq!(hasil.foto_lama, Some("foto-santri/lama.jpg".to_owned()));
    }

    #[tokio::test]
    async fn santri_yang_tidak_ada_ditolak() {
        let uji = Uji::baru();
        let mut lain = isian("Ahmad", None);
        lain.santri_id = "santri-lain".to_owned();

        let galat = uji.ubah(&lain).await.unwrap_err();

        assert!(matches!(galat, GagalUbahSantri::SantriTidakDitemukan));
    }

    #[tokio::test]
    async fn isian_salah_tidak_menyimpan_apa_pun() {
        let uji = Uji::baru();

        let galat = uji.ubah(&isian(" ", Some(png_3_4()))).await.unwrap_err();

        assert!(matches!(galat, GagalUbahSantri::Isian(_)));
        assert_eq!(uji.santri.tersimpan(SANTRI), None);
        assert!(uji.foto.path().is_empty());
    }

    #[tokio::test]
    async fn foto_baru_dihapus_lagi_bila_simpan_gagal() {
        let mut uji = Uji::baru();
        uji.santri.is_gagal = true;

        let galat = uji
            .ubah(&isian("Ahmad", Some(png_3_4())))
            .await
            .unwrap_err();

        assert!(matches!(galat, GagalUbahSantri::Penyimpanan(_)));
        assert!(uji.foto.path().is_empty());
        assert!(uji.log.semua().is_empty());
    }
}
