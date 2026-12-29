use std::time::{Duration, SystemTime};

use super::*;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::izin::domain::{BarisIzin, KeadaanKedatangan, MASA_BERLAKU, StatusTersimpan};
use crate::features::izin::memori::{IzinMemori, KedatanganMemori, SantriMemori};
use crate::features::izin::use_cases::TerbitkanIzin;
use crate::features::log::domain::KonteksAksi;
use crate::features::log::memori::PencatatMemori;
use crate::features::wilayah::domain::KodeWilayah;

fn terbit() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_797_044_400)
}

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

fn santri(id: &str, kabkota: &str) -> SantriMemori {
    SantriMemori {
        id: id.to_owned(),
        kabkota: kode(kabkota),
        is_nik_valid: true,
        dpd_id: Some(format!("dpd-{kabkota}")),
    }
}

/// Izin untuk santri-malang (Kab. Malang) dan santri-kota (Kota Malang), diterbitkan Admin.
async fn dua_izin() -> IzinMemori {
    let izin = IzinMemori::dengan_santri(vec![
        santri("santri-malang", "3507"),
        santri("santri-kota", "3573"),
    ]);
    let konteks = KonteksAksi::web(terbit(), Some("admin-1".to_owned()));
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan: &CakupanWilayah::Semua,
    };
    let kedatangan = KedatanganMemori(KeadaanKedatangan::default());
    let log = PencatatMemori::default();
    let terbitkan = TerbitkanIzin::new(&izin, &kedatangan, &log);
    for santri_id in ["santri-malang", "santri-kota"] {
        terbitkan.jalankan(santri_id, &pelaku).await.unwrap();
    }
    izin
}

/// Membatalkan izin-1 pada waktu itu; mengembalikan hasil dan log yang tercatat.
async fn batalkan(
    izin: &IzinMemori,
    waktu: SystemTime,
    cakupan: &CakupanWilayah,
) -> (Result<String, GagalBatalkanIzin>, PencatatMemori) {
    let konteks = KonteksAksi::web(waktu, Some("dpd-akun-1".to_owned()));
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan,
    };
    let log = PencatatMemori::default();
    let hasil = BatalkanIzin::new(izin, &log)
        .jalankan("izin-1", &pelaku)
        .await;
    (hasil, log)
}

async fn daftar(izin: &IzinMemori, filter: FilterIzin, pembaca: Pembaca<'_>) -> Vec<BarisIzin> {
    let halaman = DaftarIzin::new(izin).jalankan(&filter, &pembaca).await;
    halaman.unwrap().izin
}

fn dpd_malang() -> CakupanWilayah {
    CakupanWilayah::Kabkota(kode("3507"))
}

mod izn_02_pembatalan {
    use super::*;

    #[tokio::test]
    async fn dpd_membatalkan_izin_aktif_di_wilayahnya_dan_tercatat() {
        let izin = dua_izin().await;

        let (hasil, log) = batalkan(&izin, terbit(), &dpd_malang()).await;

        let santri_id = hasil.unwrap();

        assert_eq!(santri_id, "santri-malang");
        let tersimpan = &izin.semua_izin()[0];
        assert_eq!(tersimpan.status, StatusTersimpan::Dibatalkan);
        assert_eq!(tersimpan.dibatalkan_oleh.as_deref(), Some("dpd-akun-1"));
        assert_eq!(
            log.semua()[0].aksi,
            crate::features::log::domain::Aksi::IzinDibatalkan
        );
    }

    #[tokio::test]
    async fn izin_kedaluwarsa_tidak_bisa_dibatalkan() {
        let izin = dua_izin().await;

        let (hasil, _) = batalkan(&izin, terbit() + MASA_BERLAKU, &dpd_malang()).await;

        assert!(matches!(hasil, Err(GagalBatalkanIzin::IzinTidakAktif)));
    }

    #[tokio::test]
    async fn auth_03_izin_wilayah_lain_tidak_ditemukan() {
        let izin = dua_izin().await;
        let dpd_kota = CakupanWilayah::Kabkota(kode("3573"));

        let (hasil, _) = batalkan(&izin, terbit(), &dpd_kota).await;

        assert!(matches!(hasil, Err(GagalBatalkanIzin::IzinTidakDitemukan)));
    }
}

mod izn_03_daftar_izin {
    use super::*;

    #[tokio::test]
    async fn dpd_hanya_melihat_izin_wilayahnya_dengan_status_terhitung() {
        let izin = dua_izin().await;
        let filter = FilterIzin {
            status: None,
            halaman: 1,
        };
        let cakupan = dpd_malang();
        let pembaca = Pembaca {
            cakupan: &cakupan,
            sekarang: terbit() + MASA_BERLAKU,
        };

        let izin = daftar(&izin, filter, pembaca).await;

        let santri: Vec<_> = izin
            .iter()
            .map(|b| (b.santri_id.as_str(), b.status))
            .collect();
        assert_eq!(santri, [("santri-malang", StatusIzin::Kedaluwarsa)]);
    }

    #[tokio::test]
    async fn saringan_status_memilih_izin_yang_cocok() {
        let izin = dua_izin().await;
        batalkan(&izin, terbit(), &CakupanWilayah::Semua)
            .await
            .0
            .unwrap();
        let aktif = FilterIzin {
            status: Some(StatusIzin::Aktif),
            halaman: 0,
        };
        let pembaca = Pembaca {
            cakupan: &CakupanWilayah::Semua,
            sekarang: terbit(),
        };

        let izin = daftar(&izin, aktif, pembaca).await;

        let santri: Vec<_> = izin.iter().map(|b| b.santri_id.as_str()).collect();
        assert_eq!(santri, ["santri-kota"]);
    }
}
