use std::time::{Duration, SystemTime};

use super::*;
use crate::features::log::memori::PencatatMemori;
use crate::features::penitipan::memori::RepositoriLokerMemori;

#[derive(Default)]
struct Uji {
    loker: RepositoriLokerMemori,
    log: PencatatMemori,
}

impl Uji {
    fn tambah(&self) -> TambahLoker<&RepositoriLokerMemori, &PencatatMemori> {
        let waktu = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let konteks = KonteksAksi::web(waktu, Some("admin-1".to_owned()));
        TambahLoker::new(&self.loker, &self.log, konteks)
    }

    async fn kode_loker(&self) -> Vec<String> {
        let semua = LihatLoker::new(&self.loker).daftar().await.unwrap();
        semua.into_iter().map(|loker| loker.kode).collect()
    }
}

mod ttp_05_tambah_loker {
    use super::*;

    #[tokio::test]
    async fn loker_pertama_tiap_jenis_bernomor_satu_dan_tercatat_di_log() {
        let uji = Uji::default();

        uji.tambah().tambah(JenisKelamin::L).await.unwrap();
        uji.tambah().tambah(JenisKelamin::P).await.unwrap();

        assert_eq!(uji.kode_loker().await, vec!["PA-001", "PI-001"]);
        let aksi: Vec<Aksi> = uji.log.semua().iter().map(|entri| entri.aksi).collect();
        assert_eq!(aksi, vec![Aksi::LokerDitambah, Aksi::LokerDitambah]);
    }

    #[tokio::test]
    async fn loker_baru_memakai_nomor_sesudah_yang_terakhir_jenis_itu() {
        let uji = Uji::default();
        uji.tambah().tambah(JenisKelamin::L).await.unwrap();
        uji.tambah().tambah(JenisKelamin::P).await.unwrap();

        let kode = uji.tambah().tambah(JenisKelamin::L).await.unwrap();

        assert_eq!(kode, "PA-002");
    }
}
