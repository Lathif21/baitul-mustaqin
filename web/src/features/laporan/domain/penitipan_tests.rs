use std::time::{Duration, SystemTime};

use super::*;

fn loker(kode: &str, pemakai: Option<&str>) -> BarisLoker {
    BarisLoker {
        kode: kode.to_owned(),
        jenis_kelamin: JenisKelamin::L,
        pemakai: pemakai.map(|nama| PemakaiLoker {
            nomor_santri: Some("2612133507001".to_owned()),
            nama: nama.to_owned(),
        }),
    }
}

fn barang(jenis: &str, jumlah: u32, keterangan: Option<&str>) -> BarangLaporan {
    BarangLaporan {
        jenis: jenis.to_owned(),
        jumlah,
        keterangan: keterangan.map(str::to_owned),
    }
}

fn penitipan() -> PenitipanLaporan {
    PenitipanLaporan {
        nomor_santri: None,
        nama: "Santri Contoh".to_owned(),
        kode_loker: "PA-001".to_owned(),
        barang: vec![barang("Ponsel", 1, Some("hitam")), barang("Baju", 3, None)],
        dititipkan_at: SystemTime::UNIX_EPOCH + Duration::from_secs(60),
        diambil_at: None,
        cara_ambil: None,
        kejadian: vec![KejadianLaporan {
            jenis: JenisKejadian::TidakSesuai,
            keterangan: "jumlah kurang".to_owned(),
        }],
    }
}

mod lap_03_laporan_penitipan {
    use super::*;

    #[test]
    fn status_loker_kosong_dan_terisi_dengan_pemakainya() {
        let semua = [
            loker("PA-001", Some("Santri Contoh")),
            loker("PA-002", None),
        ];

        let buku = buku_penitipan(None, &semua, &[]);

        let lembar = &buku.lembar[0];
        assert_eq!(buku.nama_file, "laporan-penitipan-status-loker.xlsx");
        assert_eq!(buku.lembar.len(), 1);
        assert_eq!(lembar.baris[0][2], Sel::teks("Terisi"));
        assert_eq!(lembar.baris[0][4], Sel::teks("Santri Contoh"));
        assert_eq!(lembar.baris[1][2], Sel::teks("Kosong"));
        assert_eq!(lembar.baris[1][3], Sel::Kosong);
    }

    #[test]
    fn dengan_periode_ada_riwayat_penitipan_beserta_barang_dan_kejadian() {
        let periode = Periode::bulanan(2026, 12).unwrap();

        let buku = buku_penitipan(Some(periode), &[], &[penitipan()]);

        let riwayat = &buku.lembar[1];
        assert_eq!(riwayat.nama, "Riwayat Penitipan");
        assert_eq!(riwayat.kolom.len(), riwayat.baris[0].len());
        assert_eq!(riwayat.baris[0][3], Sel::teks("Ponsel ×1 (hitam); Baju ×3"));
        assert_eq!(riwayat.baris[0][6], Sel::Kosong);
        assert_eq!(
            riwayat.baris[0][7],
            Sel::teks("Tidak sesuai: jumlah kurang")
        );
    }
}
