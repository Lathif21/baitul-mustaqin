use jiff::Timestamp;

use super::memori::{PembuatUrut, PenyimpananMemori};
use super::*;
use crate::kedatangan::domain::{
    IsianKeluar, KedatanganAktifLokal, KonfirmasiPengambilan, KonteksPos, PenitipanLokal,
    PenolakanKeluar, PenolakanMasuk,
};
use crate::tes::selesaikan;

const SANTRI: &str = "s1";

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn pos_dengan_kedatangan(penitipan: Option<PenitipanLokal>) -> PenyimpananMemori {
    PenyimpananMemori {
        kedatangan: vec![KedatanganAktifLokal {
            id: "kd1".into(),
            santri_id: SANTRI.into(),
            kamar_nomor: "A-01".into(),
            waktu_masuk: waktu("2026-12-01T01:00:00Z"),
            penitipan,
        }],
        ..PenyimpananMemori::default()
    }
}

fn penitipan() -> PenitipanLokal {
    PenitipanLokal {
        id: "p1".into(),
        kode_tanda_terima: "TT-ABCD2345".into(),
        loker_kode: "PA-001".into(),
        barang: vec![],
    }
}

fn konteks(teks: &str) -> KonteksPos {
    KonteksPos {
        pengguna_id: Some("admin-1".into()),
        waktu: waktu(teks),
    }
}

fn permintaan(
    alasan: Option<&str>,
    pengambilan: Option<KonfirmasiPengambilan>,
) -> PermintaanScanKeluar {
    PermintaanScanKeluar {
        santri_id: SANTRI.into(),
        isian: IsianKeluar {
            alasan_keluar_awal: alasan.map(str::to_owned),
            pengambilan,
        },
    }
}

fn catat(
    pos: &PenyimpananMemori,
    permintaan: &PermintaanScanKeluar,
    konteks: &KonteksPos,
) -> Result<HasilCatatKeluar, GagalKedatangan> {
    let catat = CatatScanKeluar::new(pos, PembuatUrut::default());
    selesaikan(catat.jalankan(permintaan, konteks))
}

fn kode(galat: Result<impl std::fmt::Debug, GagalKedatangan>) -> &'static str {
    match galat.unwrap_err() {
        GagalKedatangan::Ditolak(penolakan) => penolakan.kode(),
        GagalKedatangan::DitolakKeluar(penolakan) => penolakan.kode(),
        GagalKedatangan::Penyimpanan(galat) => panic!("galat penyimpanan: {galat}"),
    }
}

mod ked_02_periksa_scan_keluar {
    use super::*;

    fn periksa(pos: &PenyimpananMemori, teks: &str) -> Result<PilihanKeluar, GagalKedatangan> {
        selesaikan(PeriksaScanKeluar::new(pos).jalankan(SANTRI, waktu(teks)))
    }

    #[test]
    fn menampilkan_kedatangan_dan_peringatan_sebelum_seminggu() {
        let pos = pos_dengan_kedatangan(Some(penitipan()));

        let pilihan = periksa(&pos, "2026-12-03T01:00:00Z").unwrap();

        assert_eq!(pilihan.kedatangan_id, "kd1");
        assert_eq!(pilihan.kamar_nomor, "A-01");
        assert!(pilihan.is_keluar_sebelum_seminggu);
        assert_eq!(pilihan.penitipan.unwrap().loker_kode, "PA-001");
    }

    #[test]
    fn santri_tanpa_kedatangan_aktif_ditolak() {
        let pos = PenyimpananMemori::default();

        assert_eq!(
            kode(periksa(&pos, "2026-12-09T01:00:00Z")),
            "kedatangan_tidak_aktif"
        );
    }

    #[test]
    fn tanda_terima_dicocokkan_sebelum_disimpan() {
        let pos = pos_dengan_kedatangan(Some(penitipan()));
        let periksa = PeriksaScanKeluar::new(&pos);
        let tanda_terima = |kode: &str| KonfirmasiPengambilan::TandaTerima { kode: kode.into() };

        let cocok = selesaikan(periksa.cocokkan(SANTRI, &tanda_terima("ABCD2345")));
        let lain = selesaikan(periksa.cocokkan(SANTRI, &tanda_terima("ZZZZ2345")));

        assert!(cocok.is_ok());
        assert_eq!(kode(lain), "penitipan_tidak_sesuai");
    }
}

mod ked_02_catat_scan_keluar {
    use super::*;

    #[test]
    fn scan_keluar_dicatat_dengan_waktu_awal_menit_dan_pengambilan() {
        let pos = pos_dengan_kedatangan(Some(penitipan()));
        let ambil = KonfirmasiPengambilan::TandaTerima {
            kode: "ABCD2345".into(),
        };

        let hasil = catat(
            &pos,
            &permintaan(None, Some(ambil)),
            &konteks("2026-12-09T01:02:33Z"),
        );

        assert_eq!(hasil.unwrap().kedatangan_id, "kd1");
        let tersimpan = pos.scan_keluar.lock().unwrap();
        assert_eq!(tersimpan[0].waktu_keluar, waktu("2026-12-09T01:02:00Z"));
        assert_eq!(tersimpan[0].santri_id, SANTRI);
        let pengambilan = tersimpan[0].keluar.pengambilan.clone().unwrap();
        assert_eq!(pengambilan.penitipan_id, "p1");
    }

    #[test]
    fn barang_belum_dikembalikan_tidak_disimpan() {
        let pos = pos_dengan_kedatangan(Some(penitipan()));

        let hasil = catat(
            &pos,
            &permintaan(None, None),
            &konteks("2026-12-09T01:00:00Z"),
        );

        assert_eq!(kode(hasil), PenolakanKeluar::BarangBelumDikembalikan.kode());
        assert!(pos.scan_keluar.lock().unwrap().is_empty());
    }

    #[test]
    fn keluar_awal_tanpa_alasan_ditolak() {
        let pos = pos_dengan_kedatangan(None);

        let hasil = catat(
            &pos,
            &permintaan(None, None),
            &konteks("2026-12-02T01:00:00Z"),
        );

        assert_eq!(kode(hasil), "alasan_keluar_awal_wajib");
    }

    #[test]
    fn scan_keluar_wajib_login() {
        let pos = pos_dengan_kedatangan(None);
        let tanpa_login = KonteksPos {
            pengguna_id: None,
            ..konteks("2026-12-09T01:00:00Z")
        };

        let hasil = catat(&pos, &permintaan(None, None), &tanpa_login);

        assert_eq!(kode(hasil), PenolakanMasuk::BelumLogin.kode());
    }
}
