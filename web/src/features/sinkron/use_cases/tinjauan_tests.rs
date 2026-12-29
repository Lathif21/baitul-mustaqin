use std::time::{Duration, SystemTime};

use super::*;
use crate::bersama::KodeKesalahan;
use crate::features::log::domain::Aksi;
use crate::features::log::memori::PencatatMemori;
use crate::features::sinkron::domain::{Penolakan, SantriAksi, StatusTinjauan};
use crate::features::sinkron::memori_tinjauan::TinjauanMemori;
use crate::features::wilayah::domain::KodeWilayah;

fn waktu(detik: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_797_044_400 + detik)
}

fn kode(nilai: &str) -> KodeWilayah {
    KodeWilayah::dari(nilai).unwrap()
}

fn aksi(id: &str, detik: u64, santri: Option<&str>) -> AksiDitolak {
    AksiDitolak {
        id: id.to_owned(),
        jenis: "scan_masuk".to_owned(),
        terjadi_at: waktu(detik),
        perangkat: "Pos utama".to_owned(),
        admin_pos: Some("admin-pos".to_owned()),
        penolakan: Penolakan::TanpaIzin,
        santri: santri.map(|id| SantriAksi {
            id: id.to_owned(),
            nomor: None,
            nama: "Santri Uji".to_owned(),
        }),
        tinjauan: None,
    }
}

/// aksi-malang (santri Kab. Malang), aksi-kota (Kota Malang), dan aksi-tanpa-santri.
fn tiga_aksi() -> TinjauanMemori {
    TinjauanMemori::dengan(vec![
        (
            Some(kode("3507")),
            aksi("aksi-malang", 10, Some("santri-malang")),
        ),
        (
            Some(kode("3573")),
            aksi("aksi-kota", 20, Some("santri-kota")),
        ),
        (None, aksi("aksi-tanpa-santri", 30, None)),
    ])
}

fn dpd_malang() -> CakupanWilayah {
    CakupanWilayah::Kabkota(kode("3507"))
}

fn perlu_ditinjau() -> FilterAksiPos {
    FilterAksiPos {
        status: StatusTinjauan::PerluDitinjau,
        halaman: 1,
    }
}

async fn daftar(tinjauan: &TinjauanMemori, cakupan: &CakupanWilayah) -> Vec<String> {
    let daftar = DaftarAksiPos::new(tinjauan);
    let aksi = daftar
        .jalankan(&perlu_ditinjau(), cakupan)
        .await
        .unwrap()
        .aksi;
    aksi.into_iter().map(|satu| satu.id).collect()
}

async fn tinjau(
    tinjauan: &TinjauanMemori,
    aksi_id: &str,
    catatan: &str,
) -> (Result<(), GagalTinjauAksi>, PencatatMemori) {
    let konteks = KonteksAksi::web(waktu(100), Some("admin-1".to_owned()));
    let log = PencatatMemori::default();
    let hasil = TinjauAksi::new(tinjauan, &log, konteks)
        .jalankan(aksi_id, catatan)
        .await;
    (hasil, log)
}

mod off_02_daftar_aksi_pos {
    use super::*;

    #[tokio::test]
    async fn admin_melihat_semua_aksi_terbaru_dulu() {
        let tinjauan = tiga_aksi();

        let aksi = daftar(&tinjauan, &CakupanWilayah::Semua).await;

        assert_eq!(aksi, ["aksi-tanpa-santri", "aksi-kota", "aksi-malang"]);
    }

    #[tokio::test]
    async fn auth_03_dpd_hanya_melihat_aksi_santri_wilayahnya() {
        let tinjauan = tiga_aksi();

        let aksi = daftar(&tinjauan, &dpd_malang()).await;

        assert_eq!(aksi, ["aksi-malang"]);
    }

    #[tokio::test]
    async fn jumlah_perlu_ditinjau_mengikuti_cakupan() {
        let tinjauan = tiga_aksi();
        let hitung = HitungPerluDitinjau::new(&tinjauan);

        let semua = hitung.jalankan(&CakupanWilayah::Semua).await.unwrap();
        let malang = hitung.jalankan(&dpd_malang()).await.unwrap();

        assert_eq!((semua, malang), (3, 1));
    }

    #[tokio::test]
    async fn auth_03_dpd_tidak_menemukan_aksi_tanpa_santri() {
        let tinjauan = tiga_aksi();
        let daftar = DaftarAksiPos::new(&tinjauan);

        let (semua, malang) = (CakupanWilayah::Semua, dpd_malang());

        let admin = daftar.temukan("aksi-tanpa-santri", &semua).await.unwrap();
        let dpd = daftar.temukan("aksi-tanpa-santri", &malang).await.unwrap();

        assert!(admin.is_some());
        assert!(dpd.is_none());
    }
}

mod off_02_tandai_ditinjau {
    use super::*;

    #[tokio::test]
    async fn admin_menandai_aksi_ditinjau_dengan_catatan_dan_tercatat() {
        let tinjauan = tiga_aksi();

        let (hasil, log) = tinjau(&tinjauan, "aksi-kota", " Izin terbit belakangan. ").await;

        hasil.unwrap();
        let aksi = tinjauan.temukan_uji("aksi-kota");
        let tanda = aksi.tinjauan.unwrap();
        assert_eq!(tanda.catatan, "Izin terbit belakangan.");
        assert_eq!(tanda.oleh.as_deref(), Some("admin-1"));
        let entri = &log.semua()[0];
        assert_eq!(entri.aksi, Aksi::AksiPosDitinjau);
        assert_eq!(entri.entitas.as_ref().unwrap().id, "aksi-kota");
        assert_eq!(entri.alasan, None);
    }

    #[tokio::test]
    async fn catatan_kosong_ditolak_tanpa_mengubah_aksi() {
        let tinjauan = tiga_aksi();

        let (hasil, log) = tinjau(&tinjauan, "aksi-kota", "  ").await;

        let galat = hasil.unwrap_err();
        assert_eq!(galat.kode(), "catatan_tinjau_kosong");
        assert!(tinjauan.temukan_uji("aksi-kota").tinjauan.is_none());
        assert!(log.semua().is_empty());
    }

    #[tokio::test]
    async fn aksi_yang_sudah_ditinjau_tidak_ditinjau_lagi() {
        let tinjauan = tiga_aksi();
        tinjau(&tinjauan, "aksi-kota", "Pertama.").await.0.unwrap();

        let (hasil, _) = tinjau(&tinjauan, "aksi-kota", "Kedua.").await;

        assert!(matches!(hasil, Err(GagalTinjauAksi::SudahDitinjau)));
        let tanda = tinjauan.temukan_uji("aksi-kota").tinjauan.unwrap();
        assert_eq!(tanda.catatan, "Pertama.");
    }

    #[tokio::test]
    async fn aksi_yang_tidak_ada_tidak_ditemukan() {
        let tinjauan = tiga_aksi();

        let (hasil, _) = tinjau(&tinjauan, "aksi-lain", "Catatan.").await;

        assert!(matches!(hasil, Err(GagalTinjauAksi::AksiTidakDitemukan)));
    }
}
