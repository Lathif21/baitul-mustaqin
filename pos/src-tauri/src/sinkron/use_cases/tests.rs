use jiff::Timestamp;
use serde_json::{Value, json};

use super::memori::{BrankasPalsu, FolderPalsu, LokalMemori, ServerPalsu};
use super::*;
use crate::sinkron::domain::{
    AksiAntre, DataSantri, GagalSinkron, HalamanTarik, PengaturanPerangkat, Perangkat,
};
use crate::tes::selesaikan;

const SANTRI: &str = "0193f3a0-0000-7000-8000-000000000501";

fn sekarang() -> Timestamp {
    "2026-12-13T02:00:00Z".parse().unwrap()
}

fn aksi(id: &str, isi: Value) -> AksiAntre {
    AksiAntre {
        id: id.to_owned(),
        jenis: "scan_masuk".to_owned(),
        terjadi_at: "2026-12-13T01:15:20Z".to_owned(),
        pengguna_id: "0193f3a0-0000-7000-8000-0000000000a1".to_owned(),
        isi,
        santri_id: None,
    }
}

fn perangkat(id: &str) -> Perangkat {
    Perangkat {
        id: id.to_owned(),
        nama: "Pos Pusat 1".to_owned(),
    }
}

fn data_santri() -> DataSantri {
    DataSantri {
        santri: json!({ "id": SANTRI }),
        izin: Vec::new(),
        kedatangan: Vec::new(),
        penitipan: Vec::new(),
    }
}

fn putaran(server: &ServerPalsu, lokal: &LokalMemori) -> Result<RingkasanSinkron, GagalSinkron> {
    selesaikan(Sinkronkan::new(server, lokal, &FolderPalsu::default()).jalankan(sekarang()))
}

mod off_02_kirim_antrean {
    use super::*;

    #[test]
    fn aksi_diterima_keluar_dari_antrean_dan_yang_ditolak_menunggu_ditinjau() {
        let mut server = ServerPalsu::default();
        server
            .tolak
            .insert("a2".to_owned(), "jeda_belum_terpenuhi".to_owned());
        let lokal = LokalMemori::default();
        lokal.keadaan().antrean = vec![aksi("a1", json!({})), aksi("a2", json!({}))];

        let ringkasan = putaran(&server, &lokal).unwrap();

        assert_eq!(
            ringkasan,
            RingkasanSinkron {
                diterima: 1,
                ditolak: 1
            }
        );
        let keadaan = lokal.keadaan();
        assert!(keadaan.antrean.is_empty());
        assert_eq!(keadaan.ditinjau[0].id, "a2");
        assert_eq!(keadaan.ditinjau[0].kode, "jeda_belum_terpenuhi");
    }

    #[test]
    fn aksi_dikirim_berurutan_paling_banyak_lima_puluh_sekaligus() {
        let server = ServerPalsu::default();
        let lokal = LokalMemori::default();
        lokal.keadaan().antrean = (0..51).map(|i| aksi(&format!("a{i}"), json!({}))).collect();

        putaran(&server, &lokal).unwrap();

        let kiriman = server.kiriman.lock().unwrap();
        assert_eq!(kiriman.len(), 2);
        assert_eq!(kiriman[0].len(), 50);
        assert_eq!(kiriman[0][0], "a0");
        assert_eq!(kiriman[1], vec!["a50".to_owned()]);
    }

    #[test]
    fn tanpa_jaringan_antrean_tetap_dan_waktu_sinkron_tidak_berubah() {
        let server = ServerPalsu {
            is_offline: true,
            ..ServerPalsu::default()
        };
        let lokal = LokalMemori::default();
        lokal.keadaan().antrean = vec![aksi("a1", json!({}))];

        let galat = putaran(&server, &lokal).unwrap_err();

        assert!(matches!(galat, GagalSinkron::TidakTerjangkau));
        assert_eq!(lokal.keadaan().antrean.len(), 1);
    }

    #[test]
    fn santri_yang_aksinya_ditolak_ditarik_ulang_dari_server() {
        let mut server = ServerPalsu::default();
        server
            .tolak
            .insert("a1".to_owned(), "tanpa_izin".to_owned());
        server.santri.insert(SANTRI.to_owned(), data_santri());
        let lokal = LokalMemori::default();
        lokal.keadaan().antrean = vec![aksi("a1", json!({ "santri_id": SANTRI }))];

        putaran(&server, &lokal).unwrap();

        assert_eq!(lokal.keadaan().santri_diganti, vec![SANTRI.to_owned()]);
    }

    #[test]
    fn santri_dicari_lewat_kedatangan_lokal_bila_isi_tanpa_santri() {
        let mut server = ServerPalsu::default();
        server
            .tolak
            .insert("a1".to_owned(), "kedatangan_sudah_keluar".to_owned());
        let lokal = LokalMemori::default();
        let mut keadaan = lokal.keadaan();
        keadaan.antrean = vec![aksi("a1", json!({ "kedatangan_id": "k1" }))];
        keadaan
            .kedatangan
            .insert("k1".to_owned(), SANTRI.to_owned());
        drop(keadaan);

        putaran(&server, &lokal).unwrap();

        assert_eq!(
            *server.santri_diminta.lock().unwrap(),
            vec![SANTRI.to_owned()]
        );
        assert_eq!(lokal.keadaan().santri_dihapus, vec![SANTRI.to_owned()]);
    }

    #[test]
    fn santri_diambil_dari_kolom_antrean_walau_kedatangan_lokal_sudah_hilang() {
        let mut server = ServerPalsu::default();
        server
            .tolak
            .insert("a1".to_owned(), "kedatangan_sudah_keluar".to_owned());
        let lokal = LokalMemori::default();
        let mut aksi = aksi("a1", json!({ "kedatangan_id": "k1" }));
        aksi.santri_id = Some(SANTRI.to_owned());
        lokal.keadaan().antrean = vec![aksi];

        putaran(&server, &lokal).unwrap();

        assert_eq!(lokal.keadaan().santri_dihapus, vec![SANTRI.to_owned()]);
    }
}

mod off_03_tarik {
    use super::*;

    fn halaman(jumlah: usize, cursor: &str, is_selesai: bool) -> HalamanTarik {
        HalamanTarik {
            baris: vec![json!({}); jumlah],
            cursor: Some(cursor.to_owned()),
            is_selesai,
        }
    }

    #[test]
    fn setiap_tabel_ditarik_sampai_selesai_dan_cursornya_disimpan() {
        let mut server = ServerPalsu::default();
        let santri = vec![halaman(1000, "1", false), halaman(3, "2", true)];
        server.halaman.insert("santri", santri);
        server.halaman.insert("kamar", vec![halaman(2, "1", true)]);
        let lokal = LokalMemori::default();

        putaran(&server, &lokal).unwrap();

        let keadaan = lokal.keadaan();
        assert_eq!(keadaan.baris["santri"], 1003);
        assert_eq!(keadaan.cursor["santri"], "2");
        assert_eq!(keadaan.baris["kamar"], 2);
    }

    #[test]
    fn waktu_sinkron_terakhir_dicatat_setelah_putaran_berhasil() {
        let lokal = LokalMemori::default();
        lokal.keadaan().pengaturan = Some(PengaturanPerangkat {
            alamat_server: "https://pos.contoh.test".to_owned(),
            perangkat: perangkat("p1"),
            sinkron_terakhir_at: None,
        });

        putaran(&ServerPalsu::default(), &lokal).unwrap();

        let pengaturan = lokal.keadaan().pengaturan.clone().unwrap();
        assert_eq!(pengaturan.sinkron_terakhir_at, Some(sekarang()));
    }

    #[test]
    fn santri_yang_di_scan_ditarik_dulu_saat_antrean_kosong() {
        let mut server = ServerPalsu::default();
        server.santri.insert(SANTRI.to_owned(), data_santri());
        let lokal = LokalMemori::default();

        selesaikan(TarikSantri::new(&server, &lokal).jalankan(SANTRI)).unwrap();

        assert_eq!(lokal.keadaan().santri_diganti, vec![SANTRI.to_owned()]);
    }

    #[test]
    fn santri_tidak_ditarik_selama_antrean_belum_terkirim() {
        let server = ServerPalsu::default();
        let lokal = LokalMemori::default();
        lokal.keadaan().antrean = vec![aksi("a1", json!({ "santri_id": SANTRI }))];

        selesaikan(TarikSantri::new(&server, &lokal).jalankan(SANTRI)).unwrap();

        assert!(server.santri_diminta.lock().unwrap().is_empty());
    }

    #[test]
    fn tanpa_jaringan_scan_tetap_memakai_salinan_lokal() {
        let server = ServerPalsu {
            is_offline: true,
            ..ServerPalsu::default()
        };
        let lokal = LokalMemori::default();

        let hasil = selesaikan(TarikSantri::new(&server, &lokal).jalankan(SANTRI));

        assert!(hasil.is_ok());
    }
}

mod priv_06_foto {
    use super::*;

    fn folder(isi: &[&str]) -> FolderPalsu {
        let folder = FolderPalsu::default();
        *folder.isi.lock().unwrap() = isi.iter().map(|satu| (*satu).to_owned()).collect();
        folder
    }

    #[test]
    fn foto_santri_tanpa_izin_aktif_dan_kedatangan_aktif_dihapus() {
        let lokal = LokalMemori::default();
        lokal.keadaan().perlu_foto = vec!["s-aktif".to_owned()];
        let folder = folder(&["s-aktif", "s-selesai", "s-sudah-dihapus"]);

        selesaikan(Sinkronkan::new(&ServerPalsu::default(), &lokal, &folder).jalankan(sekarang()))
            .unwrap();

        let mut dihapus = folder.dihapus.lock().unwrap().clone();
        dihapus.sort();
        assert_eq!(
            dihapus,
            vec!["s-selesai".to_owned(), "s-sudah-dihapus".to_owned()]
        );
    }

    #[test]
    fn foto_yang_belum_ada_diunduh_dan_santri_tanpa_foto_dilewati() {
        let mut server = ServerPalsu::default();
        server.foto.insert("s-baru".to_owned(), vec![1, 2, 3]);
        let lokal = LokalMemori::default();
        lokal.keadaan().perlu_foto = vec!["s-baru".to_owned(), "s-tanpa-foto".to_owned()];
        let folder = folder(&[]);

        selesaikan(Sinkronkan::new(&server, &lokal, &folder).jalankan(sekarang())).unwrap();

        assert_eq!(*folder.isi.lock().unwrap(), vec!["s-baru".to_owned()]);
        assert_eq!(lokal.keadaan().foto["s-baru"], "foto/s-baru");
    }
}

mod d_93_pasang {
    use super::*;

    fn isian() -> IsianPasang {
        IsianPasang {
            alamat_server: "https://pos.contoh.test".to_owned(),
            token: "token-sintetis".to_owned(),
        }
    }

    #[test]
    fn token_yang_sah_disimpan_bersama_alamat_server() {
        let server = ServerPalsu {
            perangkat: Some(perangkat("p1")),
            ..ServerPalsu::default()
        };
        let (lokal, brankas) = (LokalMemori::default(), BrankasPalsu::default());

        let hasil = selesaikan(PasangPerangkat::new(&server, &lokal, &brankas).jalankan(&isian()));

        assert_eq!(hasil.unwrap(), perangkat("p1"));
        assert_eq!(brankas.0.lock().unwrap().as_deref(), Some("token-sintetis"));
        let pengaturan = lokal.keadaan().pengaturan.clone().unwrap();
        assert_eq!(pengaturan.alamat_server, "https://pos.contoh.test");
    }

    #[test]
    fn token_yang_ditolak_server_tidak_disimpan() {
        let server = ServerPalsu::default();
        let (lokal, brankas) = (LokalMemori::default(), BrankasPalsu::default());

        let hasil = selesaikan(PasangPerangkat::new(&server, &lokal, &brankas).jalankan(&isian()));

        assert!(matches!(hasil, Err(GagalSinkron::TokenTidakSah)));
        assert!(brankas.0.lock().unwrap().is_none());
        assert!(lokal.keadaan().pengaturan.is_none());
    }

    #[test]
    fn token_perangkat_lain_ditolak_agar_data_lokal_tidak_tercampur() {
        let server = ServerPalsu {
            perangkat: Some(perangkat("p2")),
            ..ServerPalsu::default()
        };
        let (lokal, brankas) = (LokalMemori::default(), BrankasPalsu::default());
        lokal.keadaan().pengaturan = Some(PengaturanPerangkat {
            alamat_server: "https://pos.contoh.test".to_owned(),
            perangkat: perangkat("p1"),
            sinkron_terakhir_at: None,
        });

        let hasil = selesaikan(PasangPerangkat::new(&server, &lokal, &brankas).jalankan(&isian()));

        assert!(matches!(hasil, Err(GagalSinkron::PerangkatBerbeda)));
        assert!(brankas.0.lock().unwrap().is_none());
    }
}
