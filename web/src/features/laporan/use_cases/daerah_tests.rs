use std::time::SystemTime;

use super::*;
use crate::features::laporan::memori::LaporanDaerahMemori;
use crate::features::log::memori::PencatatMemori;
use crate::features::wilayah::domain::KodeWilayah;

fn filter(kode: &[&str]) -> FilterDaerah {
    let kode = kode
        .iter()
        .map(|satu| KodeWilayah::dari(satu).unwrap())
        .collect();
    FilterDaerah::baru(kode, &CakupanWilayah::Semua).unwrap()
}

fn konteks() -> KonteksAksi {
    KonteksAksi::web(SystemTime::UNIX_EPOCH, Some("admin-1".to_owned()))
}

mod lap_02_ekspor_laporan_daerah {
    use super::*;

    #[tokio::test]
    async fn tanpa_periode_mencatat_kab_kota_dan_tanpa_rentang() {
        let (repositori, log) = (LaporanDaerahMemori::default(), PencatatMemori::default());
        let ekspor = EksporLaporanDaerah::new(&repositori, &log, konteks());
        let filter = filter(&["3573", "3507"]);
        let permintaan = PermintaanDaerah {
            filter: &filter,
            periode: None,
            cakupan: &CakupanWilayah::Semua,
        };

        let buku = ekspor.jalankan(&permintaan).await.unwrap();

        assert_eq!(buku.nama_file, "laporan-daerah-3507-3573-semua.xlsx");
        let alasan = log.semua()[0].alasan.clone();
        assert_eq!(
            alasan.as_deref(),
            Some("laporan_daerah kabkota=3507,3573 tanpa_rentang")
        );
        assert_eq!(*repositori.rentang_diminta.lock().unwrap(), [None]);
    }

    #[tokio::test]
    async fn dengan_periode_membaca_rentang_periode() {
        let (repositori, log) = (LaporanDaerahMemori::default(), PencatatMemori::default());
        let ekspor = EksporLaporanDaerah::new(&repositori, &log, konteks());
        let (filter, periode) = (filter(&["3507"]), Periode::bulanan(2026, 12).unwrap());
        let permintaan = PermintaanDaerah {
            filter: &filter,
            periode: Some(periode),
            cakupan: &CakupanWilayah::Semua,
        };

        ekspor.jalankan(&permintaan).await.unwrap();

        let alasan = "laporan_daerah kabkota=3507 2026-12-01..2026-12-31";
        assert_eq!(log.semua()[0].alasan.as_deref(), Some(alasan));
        assert_eq!(
            *repositori.rentang_diminta.lock().unwrap(),
            [Some(periode.rentang())]
        );
    }
}
