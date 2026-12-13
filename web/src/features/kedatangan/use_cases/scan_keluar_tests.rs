use std::time::{Duration, SystemTime};

use super::*;
use crate::bersama::KodeKesalahan;
use crate::features::kedatangan::domain::KedatanganMasuk;
use crate::features::kedatangan::memori::RepositoriKedatanganMemori;
use crate::features::log::memori::PencatatMemori;
use crate::features::penitipan::domain::{PenitipanBaru, TitipanKedatangan};
use crate::features::penitipan::memori::RepositoriPenitipanMemori;

const DETIK_HARI: u64 = 24 * 60 * 60;

fn waktu(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
}

fn masuk() -> KedatanganMasuk {
    KedatanganMasuk {
        id: "kedatangan-1".to_owned(),
        santri_id: "santri-1".to_owned(),
        izin_id: "izin-1".to_owned(),
        kamar_id: "kamar-1".to_owned(),
        domisili_id: "domisili-1".to_owned(),
        waktu_masuk: waktu(0),
        dicatat_oleh: "admin-1".to_owned(),
        perangkat_id: "perangkat-1".to_owned(),
    }
}

fn data(alasan: Option<&str>, pengambilan: Option<Pengambilan>) -> ScanKeluarBaru {
    ScanKeluarBaru {
        kedatangan_id: "kedatangan-1".to_owned(),
        alasan_keluar_awal: alasan.map(str::to_owned),
        pengambilan,
    }
}

fn ambil(penitipan_id: &str, cara_ambil: CaraAmbil) -> Option<Pengambilan> {
    Some(Pengambilan {
        penitipan_id: penitipan_id.to_owned(),
        cara_ambil,
    })
}

#[derive(Default)]
struct Uji {
    kedatangan: RepositoriKedatanganMemori,
    penitipan: RepositoriPenitipanMemori,
    log: PencatatMemori,
}

type ScanKeluarUji<'a> =
    ScanKeluar<&'a RepositoriKedatanganMemori, &'a RepositoriPenitipanMemori, &'a PencatatMemori>;

impl Uji {
    async fn baru() -> Self {
        let uji = Self::default();
        (&uji.kedatangan).simpan_masuk(&masuk()).await.unwrap();
        uji
    }

    async fn dengan_titipan() -> Self {
        let uji = Self::baru().await;
        let titipan = TitipanKedatangan {
            kedatangan_id: "kedatangan-1".to_owned(),
            dititipkan_at: waktu(0),
            penitipan: PenitipanBaru {
                id: "penitipan-1".to_owned(),
                loker_id: "loker-1".to_owned(),
                kode_tanda_terima: "TT-0001".to_owned(),
                barang: Vec::new(),
            },
        };
        (&uji.penitipan).simpan(&titipan).await.unwrap();
        uji
    }

    fn scan(&self, pada: SystemTime) -> ScanKeluarUji<'_> {
        let port = PortScanKeluar {
            kedatangan: &self.kedatangan,
            penitipan: &self.penitipan,
            log: &self.log,
        };
        ScanKeluar::new(port, KonteksAksi::pos(pada, "admin-2", "perangkat-1"))
    }

    async fn tolak(&self, pada: SystemTime, data: &ScanKeluarBaru) -> &'static str {
        let kode = self.scan(pada).jalankan(data).await.unwrap_err().kode();
        assert!(self.kedatangan.keluar.lock().unwrap().is_empty());
        assert!(self.log.semua().is_empty());
        kode
    }

    fn keluar(&self) -> KedatanganKeluar {
        self.kedatangan.keluar.lock().unwrap()[0].clone()
    }

    fn log(&self) -> Vec<(Aksi, Option<String>)> {
        let semua = self.log.semua();
        semua
            .into_iter()
            .map(|entri| (entri.aksi, entri.alasan))
            .collect()
    }
}

mod ked_02_scan_keluar {
    use super::*;

    #[tokio::test]
    async fn mencatat_waktu_keluar_pada_awal_menit() {
        let uji = Uji::baru().await;

        uji.scan(waktu(8 * DETIK_HARI + 37))
            .jalankan(&data(None, None))
            .await
            .unwrap();

        let keluar = uji.keluar();
        assert_eq!(keluar.waktu_keluar, waktu(8 * DETIK_HARI));
        assert_eq!(keluar.dicatat_oleh, "admin-2");
        assert_eq!(keluar.alasan_keluar_awal, None);
        assert_eq!(uji.log(), vec![(Aksi::ScanKeluar, None)]);
    }

    #[tokio::test]
    async fn menolak_kedatangan_yang_tidak_aktif() {
        let uji = Uji::default();

        let kode = uji.tolak(waktu(8 * DETIK_HARI), &data(None, None)).await;

        assert_eq!(kode, "kedatangan_tidak_aktif");
    }

    #[tokio::test]
    async fn menolak_waktu_keluar_yang_tidak_setelah_masuk() {
        let uji = Uji::baru().await;

        let kode = uji.tolak(waktu(59), &data(Some("sakit"), None)).await;

        assert_eq!(kode, "waktu_keluar_tidak_sah");
    }
}

mod op_01_keluar_sebelum_seminggu {
    use super::*;

    #[tokio::test]
    async fn menolak_tanpa_alasan() {
        let uji = Uji::baru().await;

        let kode = uji.tolak(waktu(DETIK_HARI), &data(None, None)).await;

        assert_eq!(kode, "alasan_keluar_awal_wajib");
    }

    #[tokio::test]
    async fn menyimpan_alasan_dan_mencatat_kodenya_saja_di_log() {
        let uji = Uji::baru().await;

        uji.scan(waktu(DETIK_HARI))
            .jalankan(&data(Some("Sakit"), None))
            .await
            .unwrap();

        assert_eq!(uji.keluar().alasan_keluar_awal.as_deref(), Some("Sakit"));
        let kode = Some("keluar_sebelum_seminggu".to_owned());
        assert_eq!(uji.log(), vec![(Aksi::ScanKeluar, kode)]);
    }

    #[tokio::test]
    async fn alasan_diabaikan_setelah_seminggu() {
        let uji = Uji::baru().await;

        let pada = waktu(7 * DETIK_HARI);
        uji.scan(pada)
            .jalankan(&data(Some("Sakit"), None))
            .await
            .unwrap();

        assert_eq!(uji.keluar().alasan_keluar_awal, None);
    }
}

mod ttp_03_pengambilan_saat_scan_keluar {
    use super::*;

    #[tokio::test]
    async fn menolak_keluar_sebelum_barang_dikembalikan() {
        let uji = Uji::dengan_titipan().await;

        let kode = uji.tolak(waktu(8 * DETIK_HARI), &data(None, None)).await;

        assert_eq!(kode, "barang_belum_dikembalikan");
    }

    #[tokio::test]
    async fn menolak_penitipan_milik_kedatangan_lain() {
        let uji = Uji::dengan_titipan().await;
        let data = data(None, ambil("penitipan-lain", CaraAmbil::TandaTerima));

        let kode = uji.tolak(waktu(8 * DETIK_HARI), &data).await;

        assert_eq!(kode, "penitipan_tidak_sesuai");
    }

    #[tokio::test]
    async fn menolak_pengambilan_tanpa_penitipan_aktif() {
        let uji = Uji::baru().await;
        let data = data(None, ambil("penitipan-1", CaraAmbil::TandaTerima));

        let kode = uji.tolak(waktu(8 * DETIK_HARI), &data).await;

        assert_eq!(kode, "penitipan_tidak_sesuai");
    }

    #[tokio::test]
    async fn mencatat_pengambilan_dengan_kartu_santri_sebagai_tanpa_tanda_terima() {
        let uji = Uji::dengan_titipan().await;
        let data = data(None, ambil("penitipan-1", CaraAmbil::KartuSantri));

        uji.scan(waktu(8 * DETIK_HARI))
            .jalankan(&data)
            .await
            .unwrap();

        let titipan = uji.penitipan.titipan.lock().unwrap().clone();
        let pada = titipan[0].1.as_ref().map(|pada| pada.diambil_at);
        assert_eq!(pada, Some(waktu(8 * DETIK_HARI)));
        let tanpa = Some("tanpa_tanda_terima".to_owned());
        assert_eq!(
            uji.log(),
            vec![(Aksi::ScanKeluar, None), (Aksi::BarangDiambil, tanpa)]
        );
    }
}
