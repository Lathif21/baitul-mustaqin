use std::time::{Duration, SystemTime};

use super::*;
use crate::bersama::Tanggal;

fn kedatangan(
    kabkota: &str,
    jenis_kelamin: JenisKelamin,
    sebelumnya: Option<u32>,
) -> KedatanganPusat {
    KedatanganPusat {
        nomor_santri: Some("2612133507001".to_owned()),
        nama: "Santri Contoh".to_owned(),
        jenis_kelamin,
        nama_kabkota: kabkota.to_owned(),
        nama_provinsi: "Jawa Timur".to_owned(),
        waktu_masuk: SystemTime::UNIX_EPOCH + Duration::from_secs(60),
        waktu_keluar: None,
        nomor_kamar: "A-01".to_owned(),
        sebelumnya,
        ke_di_sistem: 1,
    }
}

fn desember() -> Periode {
    Periode::bulanan(2026, 12).unwrap()
}

fn semua() -> Vec<KedatanganPusat> {
    vec![
        kedatangan("Kota Malang", JenisKelamin::P, None),
        kedatangan("Kabupaten Malang", JenisKelamin::L, Some(10)),
        kedatangan("Kabupaten Malang", JenisKelamin::P, Some(1)),
    ]
}

mod lap_01_laporan_pusat {
    use super::*;

    #[test]
    fn rekap_per_kab_kota_terbanyak_dulu_dengan_baris_total() {
        let buku = buku_pusat(desember(), &semua());

        let rekap = &buku.lembar[0];
        assert_eq!(rekap.nama, "Rekap Wilayah");
        let angka = |baris: &[Sel]| baris[2..].to_vec();
        assert_eq!(rekap.baris[0][1], Sel::teks("Kabupaten Malang"));
        assert_eq!(angka(&rekap.baris[0]), [2, 1, 1, 1].map(Sel::Angka));
        assert_eq!(rekap.baris[1][1], Sel::teks("Kota Malang"));
        assert_eq!(rekap.baris[2][0], Sel::teks("Total"));
        assert_eq!(angka(&rekap.baris[2]), [3, 1, 2, 1].map(Sel::Angka));
    }

    #[test]
    fn daftar_santri_masuk_satu_baris_per_kedatangan_dengan_status() {
        let buku = buku_pusat(desember(), &semua());

        let daftar = &buku.lembar[1];
        assert_eq!(daftar.nama, "Daftar Santri Masuk");
        assert_eq!(daftar.baris.len(), 3);
        assert_eq!(daftar.kolom.len(), daftar.baris[0].len());
        assert_eq!(daftar.baris[1][2], Sel::teks("Laki-laki"));
        assert_eq!(daftar.baris[1][8], Sel::teks("Sering"));
        assert_eq!(daftar.baris[0][6], Sel::Kosong);
    }

    #[test]
    fn nama_file_memuat_periode() {
        let buku = buku_pusat(Periode::Mingguan(Tanggal::dari(2026, 12, 27).unwrap()), &[]);

        assert_eq!(buku.nama_file, "laporan-pusat-2026-12-21..2026-12-27.xlsx");
        assert_eq!(buku.lembar[0].baris.len(), 1);
    }
}
