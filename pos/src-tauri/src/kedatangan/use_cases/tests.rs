use std::sync::Mutex;

use jiff::Timestamp;

use super::memori::{PembuatUrut, PenyimpananMemori};
use super::*;
use crate::kedatangan::domain::{
    BarangDititipkan, IzinLokal, JenisBarang, JenisKelamin, Kamar, KonteksPos, LokerLokal,
    PermintaanPenitipan,
};
use crate::tes::selesaikan;

const SANTRI: &str = "s1";

fn waktu(teks: &str) -> Timestamp {
    teks.parse().unwrap()
}

fn santri_berizin() -> KeadaanSantriLokal {
    KeadaanSantriLokal {
        santri_id: SANTRI.into(),
        jenis_kelamin: JenisKelamin::L,
        is_di_pondok: false,
        izin_aktif: Some(IzinLokal {
            id: "i1".into(),
            kedaluwarsa_at: waktu("2027-01-10T00:00:00Z"),
        }),
        keluar_terakhir: None,
        is_nik_valid: true,
    }
}

fn kamar(id: &str, nomor: &str) -> Kamar {
    Kamar {
        id: id.into(),
        nomor: nomor.into(),
    }
}

fn loker(id: &str, kode: &str, penitipan_aktif: u32) -> LokerLokal {
    LokerLokal {
        id: id.into(),
        kode: kode.into(),
        penitipan_aktif,
    }
}

fn pos_dengan(santri: KeadaanSantriLokal) -> PenyimpananMemori {
    let ponsel = JenisBarang {
        id: "j1".into(),
        nama: "Ponsel".into(),
    };
    PenyimpananMemori {
        santri: vec![santri],
        kamar: vec![
            (JenisKelamin::L, kamar("k1", "A-01")),
            (JenisKelamin::P, kamar("k2", "B-01")),
        ],
        loker: vec![
            (JenisKelamin::L, loker("l1", "PA-001", 2)),
            (JenisKelamin::L, loker("l2", "PA-002", 0)),
            (JenisKelamin::P, loker("l3", "PI-001", 0)),
        ],
        jenis_barang: Mutex::new(vec![ponsel]),
        ..PenyimpananMemori::default()
    }
}

fn permintaan(kamar_id: &str, penitipan: Option<PermintaanPenitipan>) -> PermintaanScanMasuk {
    PermintaanScanMasuk {
        santri_id: SANTRI.into(),
        kamar_id: kamar_id.into(),
        penitipan,
    }
}

fn titip(loker_id: &str) -> Option<PermintaanPenitipan> {
    let barang = BarangDititipkan {
        jenis_barang_id: "j1".into(),
        jumlah: 1,
        keterangan: None,
    };
    Some(PermintaanPenitipan {
        loker_id: loker_id.into(),
        barang: vec![barang],
    })
}

fn catat(
    pos: &PenyimpananMemori,
    minta: &PermintaanScanMasuk,
    pengguna: Option<&str>,
) -> Result<HasilCatatMasuk, GagalKedatangan> {
    let pakai = CatatScanMasuk::new(pos, PembuatUrut::default());
    let konteks = KonteksPos {
        pengguna_id: pengguna.map(str::to_owned),
        waktu: waktu("2026-12-27T02:15:42.5Z"),
    };
    selesaikan(pakai.jalankan(minta, &konteks))
}

fn kode_tolak(hasil: Result<impl std::fmt::Debug, GagalKedatangan>) -> &'static str {
    match hasil {
        Err(GagalKedatangan::Ditolak(penolakan)) => penolakan.kode(),
        lain => panic!("seharusnya ditolak: {lain:?}"),
    }
}

mod ked_01_periksa {
    use super::*;

    fn periksa(santri: KeadaanSantriLokal, id: &str) -> Result<PilihanMasuk, GagalKedatangan> {
        let pos = pos_dengan(santri);
        selesaikan(PeriksaScanMasuk::new(&pos).jalankan(id, waktu("2026-12-27T02:15:00Z")))
    }

    #[test]
    fn santri_berizin_mendapat_kamar_sejenis_dan_saran_loker_paling_sepi() {
        let pilihan = periksa(santri_berizin(), SANTRI).unwrap();

        assert_eq!(
            pilihan
                .kamar
                .iter()
                .map(|k| k.id.as_str())
                .collect::<Vec<_>>(),
            ["k1"]
        );
        assert_eq!(pilihan.loker.len(), 2);
        assert_eq!(pilihan.saran_loker_id.as_deref(), Some("l2"));
    }

    #[test]
    fn santri_yang_masih_di_pondok_ditolak() {
        let santri = KeadaanSantriLokal {
            is_di_pondok: true,
            ..santri_berizin()
        };

        assert_eq!(kode_tolak(periksa(santri, SANTRI)), "masih_di_pondok");
    }

    #[test]
    fn santri_tanpa_izin_ditolak() {
        let santri = KeadaanSantriLokal {
            izin_aktif: None,
            ..santri_berizin()
        };

        assert_eq!(kode_tolak(periksa(santri, SANTRI)), "tanpa_izin");
    }

    #[test]
    fn santri_yang_belum_ada_di_salinan_lokal_ditolak() {
        assert_eq!(
            kode_tolak(periksa(santri_berizin(), "s9")),
            "data_belum_tersinkron"
        );
    }
}

mod ked_01_catat {
    use super::*;

    #[test]
    fn tanpa_penitipan_mencatat_kedatangan_dengan_waktu_dibulatkan_ke_menit() {
        let pos = pos_dengan(santri_berizin());

        let hasil = catat(&pos, &permintaan("k1", None), Some("admin-1")).unwrap();

        assert_eq!(hasil.kode_tanda_terima, None);
        let tersimpan = pos.scan_masuk.lock().unwrap();
        assert_eq!(tersimpan[0].waktu_masuk, waktu("2026-12-27T02:15:00Z"));
        assert_eq!(tersimpan[0].terjadi_at, waktu("2026-12-27T02:15:42Z"));
        assert_eq!(
            (
                tersimpan[0].izin_id.as_str(),
                tersimpan[0].pengguna_id.as_str()
            ),
            ("i1", "admin-1")
        );
    }

    #[test]
    fn dengan_penitipan_mendapat_kode_tanda_terima() {
        let pos = pos_dengan(santri_berizin());

        let hasil = catat(&pos, &permintaan("k1", titip("l1")), Some("admin-1")).unwrap();

        assert_eq!(hasil.kode_tanda_terima.as_deref(), Some("TT-UJI23456"));
        let tersimpan = pos.scan_masuk.lock().unwrap();
        assert_eq!(tersimpan[0].penitipan.as_ref().unwrap().barang.len(), 1);
    }

    #[test]
    fn belum_login_ditolak_tanpa_menulis() {
        let pos = pos_dengan(santri_berizin());

        assert_eq!(
            kode_tolak(catat(&pos, &permintaan("k1", None), None)),
            "belum_login"
        );
        assert!(pos.scan_masuk.lock().unwrap().is_empty());
    }

    #[test]
    fn kamar_lain_jenis_kelamin_ditolak() {
        let pos = pos_dengan(santri_berizin());

        let hasil = catat(&pos, &permintaan("k2", None), Some("admin-1"));

        assert_eq!(kode_tolak(hasil), "kamar_tidak_sesuai");
    }

    #[test]
    fn loker_lain_jenis_kelamin_ditolak() {
        let pos = pos_dengan(santri_berizin());

        let hasil = catat(&pos, &permintaan("k1", titip("l3")), Some("admin-1"));

        assert_eq!(kode_tolak(hasil), "loker_tidak_sesuai");
    }

    #[test]
    fn aturan_diperiksa_ulang_saat_mencatat() {
        let santri = KeadaanSantriLokal {
            is_nik_valid: false,
            ..santri_berizin()
        };
        let pos = pos_dengan(santri);

        assert_eq!(
            kode_tolak(catat(&pos, &permintaan("k1", None), Some("a"))),
            "nik_belum_valid"
        );
    }
}

mod ttp_01_jenis_barang_baru {
    use super::*;

    fn tambah(pos: &PenyimpananMemori, nama: &str) -> JenisBarang {
        let pakai = TambahJenisBarang::new(pos, PembuatUrut::default());
        let konteks = KonteksPos {
            pengguna_id: Some("admin-1".into()),
            waktu: waktu("2026-12-27T02:15:00Z"),
        };
        selesaikan(pakai.jalankan(nama, &konteks)).unwrap()
    }

    #[test]
    fn nama_baru_dibuat_dengan_id_perangkat_dan_aksi() {
        let pos = pos_dengan(santri_berizin());

        let jenis = tambah(&pos, "  Buku   tulis ");

        assert_eq!(
            (jenis.id.as_str(), jenis.nama.as_str()),
            ("id-1", "Buku tulis")
        );
        assert_eq!(pos.jenis_barang_baru.lock().unwrap().len(), 1);
    }

    #[test]
    fn nama_yang_sudah_ada_dipakai_lagi_tanpa_aksi() {
        let pos = pos_dengan(santri_berizin());

        let jenis = tambah(&pos, "PONSEL");

        assert_eq!(jenis.id, "j1");
        assert!(pos.jenis_barang_baru.lock().unwrap().is_empty());
    }
}
