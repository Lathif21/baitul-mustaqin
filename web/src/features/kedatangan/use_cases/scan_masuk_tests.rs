use std::time::{Duration, SystemTime};

use super::*;
use crate::bersama::KodeKesalahan;
use crate::features::kedatangan::domain::IzinAktif;
use crate::features::kedatangan::memori::RepositoriKedatanganMemori;
use crate::features::log::memori::PencatatMemori;
use crate::features::penitipan::domain::RingkasanJenisBarang;
use crate::features::penitipan::memori::{RepositoriJenisBarangMemori, RepositoriPenitipanMemori};

const DETIK_HARI: u64 = 24 * 60 * 60;

fn waktu(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
}

fn keadaan() -> KeadaanMasuk {
    KeadaanMasuk {
        jenis_kelamin: JenisKelamin::L,
        is_di_pondok: false,
        izin_aktif: Some(IzinAktif {
            id: "izin-1".to_owned(),
            kedaluwarsa_at: waktu(30 * DETIK_HARI),
        }),
        keluar_terakhir: None,
        is_nik_valid: true,
        domisili_id: Some("domisili-1".to_owned()),
    }
}

fn penitipan() -> PenitipanBaru {
    PenitipanBaru {
        id: "penitipan-1".to_owned(),
        loker_id: "loker-l".to_owned(),
        kode_tanda_terima: "TT-0001".to_owned(),
        barang: vec![BarangBaru {
            id: "barang-1".to_owned(),
            jenis_barang_id: "jb-pos-1".to_owned(),
            jumlah: 1,
            keterangan: None,
        }],
    }
}

fn data(penitipan: Option<PenitipanBaru>) -> ScanMasukBaru {
    ScanMasukBaru {
        kedatangan_id: "kedatangan-1".to_owned(),
        santri_id: "santri-1".to_owned(),
        izin_id: "izin-1".to_owned(),
        kamar_id: "kamar-l".to_owned(),
        penitipan,
    }
}

fn per_jenis_kelamin(awalan: &str) -> Vec<(String, JenisKelamin)> {
    vec![
        (format!("{awalan}-l"), JenisKelamin::L),
        (format!("{awalan}-p"), JenisKelamin::P),
    ]
}

/// "jb-pos-1" buatan perangkat sudah digabung ke "jb-server" (D-78).
async fn jenis_barang_dengan_alias() -> RepositoriJenisBarangMemori {
    let jenis_barang = RepositoriJenisBarangMemori::default();
    let ponsel = RingkasanJenisBarang {
        id: "jb-server".to_owned(),
        nama: "Ponsel".to_owned(),
    };
    (&jenis_barang).buat_dengan_id(&ponsel).await.unwrap();
    (&jenis_barang)
        .tambah_alias("jb-pos-1", "jb-server")
        .await
        .unwrap();
    jenis_barang
}

struct Uji {
    kedatangan: RepositoriKedatanganMemori,
    penitipan: RepositoriPenitipanMemori,
    jenis_barang: RepositoriJenisBarangMemori,
    log: PencatatMemori,
}

type ScanMasukUji<'a> = ScanMasuk<
    &'a RepositoriKedatanganMemori,
    &'a RepositoriPenitipanMemori,
    &'a RepositoriJenisBarangMemori,
    &'a PencatatMemori,
>;

impl Uji {
    async fn baru(keadaan: KeadaanMasuk) -> Self {
        Self {
            kedatangan: RepositoriKedatanganMemori {
                santri: vec![("santri-1".to_owned(), keadaan)],
                kamar: per_jenis_kelamin("kamar"),
                ..Default::default()
            },
            penitipan: RepositoriPenitipanMemori {
                loker: per_jenis_kelamin("loker"),
                ..Default::default()
            },
            jenis_barang: jenis_barang_dengan_alias().await,
            log: PencatatMemori::default(),
        }
    }

    fn scan(&self) -> ScanMasukUji<'_> {
        let port = PortScanMasuk {
            kedatangan: &self.kedatangan,
            penitipan: &self.penitipan,
            jenis_barang: &self.jenis_barang,
            log: &self.log,
        };
        ScanMasuk::new(port, KonteksAksi::pos(waktu(37), "admin-1", "perangkat-1"))
    }

    async fn tolak(&self, data: &ScanMasukBaru) -> &'static str {
        let kode = self.scan().jalankan(data).await.unwrap_err().kode();
        assert!(self.kedatangan.masuk.lock().unwrap().is_empty());
        assert!(self.penitipan.titipan.lock().unwrap().is_empty());
        assert!(self.log.semua().is_empty());
        kode
    }

    fn aksi_log(&self) -> Vec<Aksi> {
        self.log.semua().iter().map(|entri| entri.aksi).collect()
    }
}

mod ked_01_scan_masuk {
    use super::*;

    #[tokio::test]
    async fn mencatat_kedatangan_dengan_domisili_terkini_pada_awal_menit() {
        let uji = Uji::baru(keadaan()).await;

        uji.scan().jalankan(&data(None)).await.unwrap();

        let masuk = uji.kedatangan.masuk.lock().unwrap().clone();
        assert_eq!(masuk.len(), 1);
        assert_eq!(masuk[0].domisili_id, "domisili-1");
        assert_eq!(masuk[0].waktu_masuk, waktu(0));
        assert_eq!(masuk[0].dicatat_oleh, "admin-1");
        assert_eq!(masuk[0].perangkat_id, "perangkat-1");
        assert_eq!(uji.aksi_log(), vec![Aksi::ScanMasuk]);
    }

    #[tokio::test]
    async fn menolak_santri_yang_tidak_ada() {
        let uji = Uji::baru(keadaan()).await;
        let data = ScanMasukBaru {
            santri_id: "santri-lain".to_owned(),
            ..data(None)
        };

        assert_eq!(uji.tolak(&data).await, "santri_tidak_ditemukan");
    }

    #[tokio::test]
    async fn menerapkan_aturan_bersama_pada_waktu_kejadian() {
        let tanpa_izin = KeadaanMasuk {
            izin_aktif: None,
            ..keadaan()
        };
        let uji = Uji::baru(tanpa_izin).await;

        assert_eq!(uji.tolak(&data(None)).await, "tanpa_izin");
    }

    #[tokio::test]
    async fn menolak_jeda_yang_belum_terpenuhi() {
        let baru_keluar = KeadaanMasuk {
            keluar_terakhir: Some(waktu(0) - Duration::from_secs(DETIK_HARI)),
            ..keadaan()
        };
        let uji = Uji::baru(baru_keluar).await;

        assert_eq!(uji.tolak(&data(None)).await, "jeda_belum_terpenuhi");
    }

    #[tokio::test]
    async fn menolak_izin_yang_bukan_izin_aktif_santri() {
        let uji = Uji::baru(keadaan()).await;
        let data = ScanMasukBaru {
            izin_id: "izin-lama".to_owned(),
            ..data(None)
        };

        assert_eq!(uji.tolak(&data).await, "izin_tidak_sesuai");
    }

    #[tokio::test]
    async fn menolak_kamar_untuk_jenis_kelamin_lain() {
        let uji = Uji::baru(keadaan()).await;
        let data = ScanMasukBaru {
            kamar_id: "kamar-p".to_owned(),
            ..data(None)
        };

        assert_eq!(uji.tolak(&data).await, "kamar_tidak_sesuai");
    }
}

mod ttp_01_penitipan_saat_scan_masuk {
    use super::*;

    #[tokio::test]
    async fn menyimpan_penitipan_dengan_id_jenis_barang_server() {
        let uji = Uji::baru(keadaan()).await;

        uji.scan().jalankan(&data(Some(penitipan()))).await.unwrap();

        let titipan = uji.penitipan.titipan.lock().unwrap().clone();
        let (titipan, _) = &titipan[0];
        assert_eq!(titipan.kedatangan_id, "kedatangan-1");
        assert_eq!(titipan.dititipkan_at, waktu(0));
        assert_eq!(titipan.penitipan.barang[0].jenis_barang_id, "jb-server");
        assert_eq!(
            uji.aksi_log(),
            vec![Aksi::ScanMasuk, Aksi::BarangDititipkan]
        );
    }

    #[tokio::test]
    async fn menolak_loker_untuk_jenis_kelamin_lain() {
        let uji = Uji::baru(keadaan()).await;
        let penitipan = PenitipanBaru {
            loker_id: "loker-p".to_owned(),
            ..penitipan()
        };

        assert_eq!(
            uji.tolak(&data(Some(penitipan))).await,
            "loker_tidak_sesuai"
        );
    }

    #[tokio::test]
    async fn menolak_jenis_barang_yang_tidak_dikenal() {
        let uji = Uji::baru(keadaan()).await;
        let mut penitipan = penitipan();
        penitipan.barang[0].jenis_barang_id = "jb-asing".to_owned();

        let kode = uji.tolak(&data(Some(penitipan))).await;

        assert_eq!(kode, "jenis_barang_tidak_ditemukan");
    }

    #[tokio::test]
    async fn menolak_kode_tanda_terima_yang_sudah_dipakai() {
        let uji = Uji::baru(keadaan()).await;
        let lama = TitipanKedatangan {
            kedatangan_id: "kedatangan-lama".to_owned(),
            dititipkan_at: waktu(0),
            penitipan: penitipan(),
        };
        (&uji.penitipan).simpan(&lama).await.unwrap();
        let baru = PenitipanBaru {
            id: "penitipan-2".to_owned(),
            ..penitipan()
        };

        let galat = uji.scan().jalankan(&data(Some(baru))).await.unwrap_err();

        assert_eq!(galat.kode(), "kode_tanda_terima_dipakai");
        assert!(uji.kedatangan.masuk.lock().unwrap().is_empty());
    }
}
