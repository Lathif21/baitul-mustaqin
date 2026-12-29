use std::time::{Duration, SystemTime};

use super::*;
use crate::bersama::KodeKesalahan;
use crate::features::kedatangan::domain::{ScanKeluarBaru, ScanMasukBaru};
use crate::features::sinkron::domain::JenisBarangBaru;
use crate::features::sinkron::memori::{
    PemeriksaPenggunaMemori, PenanganJenisBarangMemori, PenanganKedatanganMemori,
    RepositoriAksiMemori,
};

struct Uji {
    aksi: RepositoriAksiMemori,
    pengguna: PemeriksaPenggunaMemori,
    jenis_barang: PenanganJenisBarangMemori,
    kedatangan: PenanganKedatanganMemori,
}

impl Uji {
    fn baru() -> Self {
        Self {
            aksi: RepositoriAksiMemori::default(),
            pengguna: PemeriksaPenggunaMemori {
                admin_aktif: vec!["admin-1".to_owned()],
            },
            jenis_barang: PenanganJenisBarangMemori::default(),
            kedatangan: PenanganKedatanganMemori::default(),
        }
    }

    async fn terima(&self, aksi: &AksiPerangkat) -> HasilAksi {
        let port = PortTerimaAksi {
            aksi: &self.aksi,
            pengguna: &self.pengguna,
            jenis_barang: &self.jenis_barang,
            kedatangan: &self.kedatangan,
        };
        TerimaAksi::new(port).jalankan(aksi).await.unwrap()
    }

    fn jumlah_tersimpan(&self) -> usize {
        self.aksi.tersimpan.lock().unwrap().len()
    }
}

fn aksi(pengguna_id: &str, isi: IsiAksi) -> AksiPerangkat {
    AksiPerangkat {
        id: "aksi-1".to_owned(),
        perangkat_id: "perangkat-1".to_owned(),
        pengguna_id: pengguna_id.to_owned(),
        terjadi_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000),
        jenis: "jenis_barang_baru".to_owned(),
        isi_mentah: "{}".to_owned(),
        isi,
    }
}

fn jenis_barang_baru() -> IsiAksi {
    IsiAksi::JenisBarangBaru(JenisBarangBaru {
        jenis_barang_id: "jb-1".to_owned(),
        nama: "Ponsel".to_owned(),
    })
}

mod off_02_terima_aksi {
    use super::*;

    #[tokio::test]
    async fn aksi_diterima_disimpan_bersama_hasilnya() {
        let uji = Uji::baru();

        let hasil = uji.terima(&aksi("admin-1", jenis_barang_baru())).await;

        let diharapkan = Some("jb-1".to_owned());
        assert_eq!(
            hasil,
            HasilAksi::Diterima {
                jenis_barang_id: diharapkan
            }
        );
        assert_eq!(uji.jumlah_tersimpan(), 1);
    }

    #[tokio::test]
    async fn aksi_yang_sama_dua_kali_diproses_sekali() {
        let uji = Uji::baru();
        let pertama = uji.terima(&aksi("admin-1", jenis_barang_baru())).await;

        let kedua = uji.terima(&aksi("admin-1", jenis_barang_baru())).await;

        assert_eq!(kedua, pertama);
        assert_eq!(uji.jumlah_tersimpan(), 1);
        assert_eq!(uji.jenis_barang.diminta.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn pengguna_yang_bukan_admin_aktif_ditolak_dan_tetap_disimpan() {
        let uji = Uji::baru();

        let hasil = uji.terima(&aksi("dpd-1", jenis_barang_baru())).await;

        let diharapkan = HasilAksi::Ditolak(Penolakan::PenggunaTidakBerwenang);
        assert_eq!(hasil, diharapkan);
        assert_eq!(uji.jumlah_tersimpan(), 1);
        assert!(uji.jenis_barang.diminta.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn jenis_tidak_dikenal_dan_isi_tidak_sah_ditolak() {
        let uji = Uji::baru();

        let tak_dikenal = uji
            .terima(&aksi("admin-1", IsiAksi::JenisTidakDikenal))
            .await;
        let mut kedua = aksi("admin-1", IsiAksi::TidakSah);
        kedua.id = "aksi-2".to_owned();
        let tidak_sah = uji.terima(&kedua).await;

        let jenis = HasilAksi::Ditolak(Penolakan::JenisAksiTidakDikenal);
        assert_eq!(tak_dikenal, jenis);
        assert_eq!(tidak_sah, HasilAksi::Ditolak(Penolakan::IsiTidakSah));
    }
}

fn scan_masuk() -> IsiAksi {
    IsiAksi::ScanMasuk(ScanMasukBaru {
        kedatangan_id: "kedatangan-1".to_owned(),
        santri_id: "santri-1".to_owned(),
        izin_id: "izin-1".to_owned(),
        kamar_id: "kamar-1".to_owned(),
        penitipan: None,
    })
}

fn scan_keluar() -> IsiAksi {
    IsiAksi::ScanKeluar(ScanKeluarBaru {
        kedatangan_id: "kedatangan-1".to_owned(),
        alasan_keluar_awal: None,
        pengambilan: None,
    })
}

mod ked_01_ked_02_aksi_scan {
    use super::*;

    #[tokio::test]
    async fn scan_masuk_dan_keluar_diteruskan_ke_fitur_kedatangan() {
        let uji = Uji::baru();
        let mut keluar = aksi("admin-1", scan_keluar());
        keluar.id = "aksi-2".to_owned();

        uji.terima(&aksi("admin-1", scan_masuk())).await;
        uji.terima(&keluar).await;

        assert_eq!(*uji.kedatangan.masuk.lock().unwrap(), vec!["kedatangan-1"]);
        assert_eq!(*uji.kedatangan.keluar.lock().unwrap(), vec!["kedatangan-1"]);
        assert_eq!(uji.jumlah_tersimpan(), 2);
    }

    #[test]
    fn setiap_kode_penolakan_terbaca_kembali() {
        for penolakan in Penolakan::SEMUA {
            assert_eq!(Penolakan::dari_kode(penolakan.kode()), Some(penolakan));
        }
    }
}
