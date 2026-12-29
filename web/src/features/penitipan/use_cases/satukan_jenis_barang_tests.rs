use std::time::{Duration, SystemTime};

use super::*;
use crate::features::log::memori::PencatatMemori;
use crate::features::penitipan::memori::RepositoriJenisBarangMemori;
use crate::features::penitipan::use_cases::LihatJenisBarang;

#[derive(Default)]
struct Uji {
    jenis: RepositoriJenisBarangMemori,
    log: PencatatMemori,
}

impl Uji {
    fn satukan(&self) -> SatukanJenisBarang<&RepositoriJenisBarangMemori, &PencatatMemori> {
        let waktu = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let konteks = KonteksAksi::pos(waktu, "admin-1", "perangkat-1");
        SatukanJenisBarang::new(&self.jenis, &self.log, konteks)
    }

    async fn jumlah_jenis(&self) -> usize {
        LihatJenisBarang::new(&self.jenis)
            .daftar()
            .await
            .unwrap()
            .len()
    }

    fn aksi_log(&self) -> Vec<Aksi> {
        self.log.semua().iter().map(|entri| entri.aksi).collect()
    }
}

mod ttp_01_jenis_barang_dari_pos {
    use super::*;

    #[tokio::test]
    async fn nama_baru_dibuat_dengan_id_perangkat() {
        let uji = Uji::default();

        let id = uji
            .satukan()
            .jalankan("jb-pos-1", " Ponsel ")
            .await
            .unwrap();

        assert_eq!(id, "jb-pos-1");
        assert_eq!(uji.aksi_log(), vec![Aksi::JenisBarangDibuat]);
    }

    #[tokio::test]
    async fn nama_yang_sudah_ada_digabung_ke_jenis_itu() {
        let uji = Uji::default();
        uji.satukan().jalankan("jb-pos-1", "Ponsel").await.unwrap();

        let id = uji.satukan().jalankan("jb-pos-2", "PONSEL").await.unwrap();

        assert_eq!(id, "jb-pos-1");
        assert_eq!(uji.jumlah_jenis().await, 1);
        let diharapkan = vec![Aksi::JenisBarangDibuat, Aksi::JenisBarangDigabung];
        assert_eq!(uji.aksi_log(), diharapkan);
    }

    #[tokio::test]
    async fn id_perangkat_yang_sama_tidak_diproses_lagi() {
        let uji = Uji::default();
        uji.satukan().jalankan("jb-pos-1", "Ponsel").await.unwrap();
        uji.satukan().jalankan("jb-pos-2", "ponsel").await.unwrap();

        let ulang = uji.satukan().jalankan("jb-pos-2", "ponsel").await.unwrap();

        assert_eq!(ulang, "jb-pos-1");
        assert_eq!(uji.aksi_log().len(), 2);
    }

    #[tokio::test]
    async fn nama_kosong_ditolak() {
        let uji = Uji::default();

        let hasil = uji.satukan().jalankan("jb-pos-1", "  ").await;

        assert!(matches!(hasil, Err(GagalSatukanJenisBarang::NamaKosong)));
        assert!(uji.aksi_log().is_empty());
    }
}
