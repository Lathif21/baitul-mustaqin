use std::time::Duration;

use super::*;
use std::time::SystemTime;

use crate::features::izin::domain::{IzinDitolak, KeadaanKedatangan, MASA_BERLAKU, Pembaca};
use crate::features::izin::memori::{IzinMemori, KedatanganMemori, SantriMemori};
use crate::features::log::domain::{Aksi, KonteksAksi};
use crate::features::log::memori::PencatatMemori;
use crate::features::wilayah::domain::KodeWilayah;

/// 12 Desember 2026 pukul 10.00 WIB.
fn sekarang() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_797_044_400)
}

fn santri(id: &str, kabkota: &str) -> SantriMemori {
    SantriMemori {
        id: id.to_owned(),
        kabkota: KodeWilayah::dari(kabkota).unwrap(),
        is_nik_valid: true,
        dpd_id: Some(format!("dpd-{kabkota}")),
    }
}

fn dpd_malang() -> CakupanWilayah {
    CakupanWilayah::Kabkota(KodeWilayah::dari("3507").unwrap())
}

fn konteks() -> KonteksAksi {
    KonteksAksi::web(sekarang(), Some("dpd-akun-1".to_owned()))
}

fn tidak_di_pondok() -> KedatanganMemori {
    KedatanganMemori(KeadaanKedatangan::default())
}

/// Izin, kedatangan, dan log memori satu tes; penerbitan oleh DPD Kab. Malang.
struct Uji {
    izin: IzinMemori,
    kedatangan: KedatanganMemori,
    log: PencatatMemori,
}

impl Uji {
    fn dengan(santri: SantriMemori, kedatangan: KedatanganMemori) -> Self {
        Self {
            izin: IzinMemori::dengan_santri(vec![santri]),
            kedatangan,
            log: PencatatMemori::default(),
        }
    }

    async fn terbitkan(&self, santri_id: &str) -> Result<String, GagalTerbitkanIzin> {
        let (konteks, cakupan) = (konteks(), dpd_malang());
        let pelaku = Pelaku {
            konteks: &konteks,
            cakupan: &cakupan,
        };
        TerbitkanIzin::new(&self.izin, &self.kedatangan, &self.log)
            .jalankan(santri_id, &pelaku)
            .await
    }
}

fn pembaca(cakupan: &CakupanWilayah) -> Pembaca<'_> {
    Pembaca {
        cakupan,
        sekarang: sekarang(),
    }
}

mod izn_01_terbitkan_izin {
    use super::*;

    #[tokio::test]
    async fn izin_tersimpan_atas_dpd_domisili_dan_kedaluwarsa_30_hari() {
        let uji = Uji::dengan(santri("santri-1", "3507"), tidak_di_pondok());

        let id = uji.terbitkan("santri-1").await.unwrap();

        let tersimpan = &uji.izin.semua_izin()[0];
        assert_eq!(tersimpan.id, id);
        assert_eq!(tersimpan.izin.dpd_id, "dpd-3507");
        assert_eq!(tersimpan.izin.kedaluwarsa_at, sekarang() + MASA_BERLAKU);
        assert_eq!(
            tersimpan.izin.diterbitkan_oleh.as_deref(),
            Some("dpd-akun-1")
        );
    }

    #[tokio::test]
    async fn log_01_penerbitan_dicatat_dengan_id_izin_saja() {
        let uji = Uji::dengan(santri("santri-1", "3507"), tidak_di_pondok());

        let id = uji.terbitkan("santri-1").await.unwrap();

        let entri = uji.log.semua();
        assert_eq!(entri.len(), 1);
        assert_eq!(entri[0].aksi, Aksi::IzinDiterbitkan);
        assert_eq!(
            entri[0].entitas.as_ref().map(|e| (e.jenis, e.id.as_str())),
            Some(("izin", id.as_str()))
        );
    }

    #[tokio::test]
    async fn menolak_izin_kedua_dan_tidak_mencatat_log() {
        let uji = Uji::dengan(santri("santri-1", "3507"), tidak_di_pondok());
        uji.terbitkan("santri-1").await.unwrap();

        let kedua = uji.terbitkan("santri-1").await;

        assert!(matches!(
            kedua,
            Err(GagalTerbitkanIzin::Ditolak(IzinDitolak::IzinAktifSudahAda))
        ));
        assert_eq!((uji.izin.semua_izin().len(), uji.log.semua().len()), (1, 1));
    }

    #[tokio::test]
    async fn menolak_santri_yang_sedang_di_pondok() {
        let di_pondok = KedatanganMemori(KeadaanKedatangan {
            is_di_pondok: true,
            keluar_terakhir: None,
        });
        let uji = Uji::dengan(santri("santri-1", "3507"), di_pondok);

        let hasil = uji.terbitkan("santri-1").await;

        assert!(matches!(
            hasil,
            Err(GagalTerbitkanIzin::Ditolak(IzinDitolak::SantriDiPondok))
        ));
    }

    #[tokio::test]
    async fn auth_03_santri_di_luar_wilayah_dpd_tidak_ditemukan() {
        let uji = Uji::dengan(santri("santri-kota", "3573"), tidak_di_pondok());

        let hasil = uji.terbitkan("santri-kota").await;

        assert!(matches!(
            hasil,
            Err(GagalTerbitkanIzin::SantriTidakDitemukan)
        ));
    }
}

mod izn_01_siapkan_penerbitan {
    use super::*;

    #[tokio::test]
    async fn jeda_belum_terpenuhi_diperingatkan_tanpa_menolak() {
        let izin = IzinMemori::dengan_santri(vec![santri("santri-1", "3507")]);
        let keluar = sekarang() - Duration::from_secs(10 * 24 * 60 * 60);
        let kedatangan = KedatanganMemori(KeadaanKedatangan {
            is_di_pondok: false,
            keluar_terakhir: Some(keluar),
        });

        let siap = SiapkanPenerbitan::new(&izin, &kedatangan)
            .jalankan("santri-1", &pembaca(&dpd_malang()))
            .await
            .unwrap()
            .unwrap();

        assert_eq!(siap.penolakan, None);
        assert_eq!(siap.boleh_masuk, Some(Tanggal::dari(2027, 1, 2).unwrap()));
    }

    #[tokio::test]
    async fn nik_03_santri_tanpa_nik_valid_ditandai_ditolak() {
        let mut lama = santri("santri-lama", "3507");
        lama.is_nik_valid = false;
        let izin = IzinMemori::dengan_santri(vec![lama]);

        let siap = SiapkanPenerbitan::new(&izin, &tidak_di_pondok())
            .jalankan("santri-lama", &pembaca(&dpd_malang()))
            .await
            .unwrap()
            .unwrap();

        assert_eq!(siap.penolakan, Some(IzinDitolak::NikBelumValid));
    }
}
