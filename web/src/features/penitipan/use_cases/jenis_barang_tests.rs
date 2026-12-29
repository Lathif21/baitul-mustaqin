use std::time::{Duration, SystemTime};

use super::*;
use crate::features::log::memori::PencatatMemori;
use crate::features::penitipan::memori::RepositoriJenisBarangMemori;

#[derive(Default)]
struct Uji {
    jenis: RepositoriJenisBarangMemori,
    log: PencatatMemori,
}

impl Uji {
    fn kelola(&self) -> KelolaJenisBarang<&RepositoriJenisBarangMemori, &PencatatMemori> {
        let waktu = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let konteks = KonteksAksi::web(waktu, Some("admin-1".to_owned()));
        KelolaJenisBarang::new(&self.jenis, &self.log, konteks)
    }

    async fn nama(&self, id: &str) -> String {
        LihatJenisBarang::new(&self.jenis)
            .temukan(id)
            .await
            .unwrap()
            .nama
    }

    fn aksi_log(&self) -> Vec<Aksi> {
        self.log.semua().iter().map(|entri| entri.aksi).collect()
    }
}

mod ttp_01_master_jenis_barang {
    use super::*;

    #[tokio::test]
    async fn jenis_barang_baru_tersimpan_dan_tercatat_di_log() {
        let uji = Uji::default();

        let id = uji.kelola().buat("Ponsel").await.unwrap();

        assert_eq!(uji.nama(&id).await, "Ponsel");
        assert_eq!(uji.aksi_log(), vec![Aksi::JenisBarangDibuat]);
    }

    #[tokio::test]
    async fn nama_yang_sama_ditolak_tanpa_membedakan_huruf() {
        let uji = Uji::default();
        uji.kelola().buat("Ponsel").await.unwrap();

        let hasil = uji.kelola().buat("PONSEL").await;

        assert!(matches!(hasil, Err(GagalSimpanJenisBarang::NamaSudahAda)));
        assert_eq!(uji.aksi_log(), vec![Aksi::JenisBarangDibuat]);
    }

    #[tokio::test]
    async fn mengganti_nama_jenis_barang_tercatat_di_log() {
        let uji = Uji::default();
        let id = uji.kelola().buat("Ponsel").await.unwrap();

        uji.kelola()
            .ganti_nama(&id, "Telepon genggam")
            .await
            .unwrap();

        assert_eq!(uji.nama(&id).await, "Telepon genggam");
        let diharapkan = vec![Aksi::JenisBarangDibuat, Aksi::JenisBarangDiubah];
        assert_eq!(uji.aksi_log(), diharapkan);
    }

    #[tokio::test]
    async fn jenis_barang_yang_tidak_ada_tidak_ditemukan_dan_tidak_dicatat() {
        let uji = Uji::default();

        let hasil = uji.kelola().ganti_nama("jenis-9", "Buku").await;

        assert!(matches!(hasil, Err(GagalSimpanJenisBarang::TidakDitemukan)));
        assert!(uji.aksi_log().is_empty());
    }
}
