use std::time::{Duration, SystemTime};

use super::*;
use crate::features::kamar::domain::DataKamar;
use crate::features::kamar::memori::RepositoriKamarMemori;
use crate::features::kedatangan::memori_penghuni::PenghuniKamarMemori;
use crate::features::log::domain::Aksi;
use crate::features::log::memori::PencatatMemori;
use crate::features::santri::domain::JenisKelamin;

fn konteks() -> KonteksAksi {
    KonteksAksi::web(SystemTime::UNIX_EPOCH, Some("admin-1".to_owned()))
}

async fn kamar_a01(kamar: &RepositoriKamarMemori) -> String {
    let data = DataKamar {
        nomor: "A-01".to_owned(),
        jenis_kelamin: JenisKelamin::L,
    };
    kamar.buat(&data).await.unwrap()
}

fn pada_menit_pertama() -> Result<PilihanRiwayat, PilihanTidakSah> {
    Ok(PilihanRiwayat::PadaWaktu(
        SystemTime::UNIX_EPOCH + Duration::from_secs(60),
    ))
}

mod lap_04_ekspor_riwayat_kamar {
    use super::*;

    #[tokio::test]
    async fn mencatat_ekspor_dengan_id_kamar_dan_waktu_tanpa_nama() {
        let (kamar, penghuni, log) = Default::default();
        let id = kamar_a01(&kamar).await;
        let lihat = LihatRiwayatKamar::new(&kamar, &penghuni);
        let ekspor = EksporRiwayatKamar::new(lihat, &log, konteks());
        let permintaan = PermintaanRiwayatKamar {
            kamar_id: &id,
            pilihan: pada_menit_pertama(),
            label: "1970-01-01T07:01",
        };

        let buku = ekspor.jalankan(permintaan).await.unwrap();

        assert_eq!(buku.nama_file, "riwayat-kamar-A-01-1970-01-01T07:01.xlsx");
        let entri = log.semua();
        assert_eq!(entri.len(), 1);
        assert_eq!(entri[0].aksi, Aksi::LaporanDiekspor);
        let alasan = format!("riwayat_kamar kamar={id} 1970-01-01T07:01");
        assert_eq!(entri[0].alasan.as_deref(), Some(alasan.as_str()));
    }

    #[tokio::test]
    async fn pilihan_tidak_sah_tidak_diekspor_dan_tidak_dicatat() {
        let (kamar, penghuni, log): (RepositoriKamarMemori, PenghuniKamarMemori, PencatatMemori) =
            Default::default();
        let id = kamar_a01(&kamar).await;
        let ekspor =
            EksporRiwayatKamar::new(LihatRiwayatKamar::new(&kamar, &penghuni), &log, konteks());
        let permintaan = PermintaanRiwayatKamar {
            kamar_id: &id,
            pilihan: Err(PilihanTidakSah::TerlaluPanjang),
            label: "x",
        };

        let hasil = ekspor.jalankan(permintaan).await;

        assert!(matches!(
            hasil,
            Err(GagalEkspor::PilihanTidakSah(
                PilihanTidakSah::TerlaluPanjang
            ))
        ));
        assert!(log.semua().is_empty());
    }
}
