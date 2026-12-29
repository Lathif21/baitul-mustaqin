use super::*;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::laporan::domain::filter_daerah::{FilterDaerah, FilterDaerahTidakSah};
use crate::features::wilayah::domain::KodeWilayah;

fn kode(teks: &str) -> KodeWilayah {
    KodeWilayah::dari(teks).unwrap()
}

fn alamat() -> AlamatLaporan {
    AlamatLaporan {
        alamat_detail: Some("Jl. Melati 5".to_owned()),
        rt: Some("001".to_owned()),
        rw: Some("002".to_owned()),
        desa: Some("Desa Contoh".to_owned()),
        kecamatan: Some("Kecamatan Contoh".to_owned()),
        kabkota: "Kabupaten Malang".to_owned(),
        provinsi: "Jawa Timur".to_owned(),
    }
}

fn santri(sebelumnya: Option<u32>, jumlah_di_sistem: u32) -> SantriDaerah {
    SantriDaerah {
        nomor_santri: None,
        nama: "Santri Contoh".to_owned(),
        jenis_kelamin: JenisKelamin::P,
        tanggal_lahir: None,
        alamat: alamat(),
        no_hp: Some("081234567890".to_owned()),
        email: None,
        masuk_terakhir: None,
        keluar_terakhir: None,
        sebelumnya,
        jumlah_di_sistem,
    }
}

mod lap_02_laporan_daerah {
    use super::*;

    #[test]
    fn alamat_lengkap_dari_jalan_sampai_provinsi() {
        let teks = alamat().lengkap();

        assert_eq!(
            teks,
            "Jl. Melati 5, RT 001/RW 002, Desa Contoh, Kecamatan Contoh, Kabupaten Malang, \
             Jawa Timur"
        );
    }

    #[test]
    fn alamat_data_lama_tanpa_desa_tetap_terbaca() {
        let lama = AlamatLaporan {
            kabkota: "Kabupaten Malang".to_owned(),
            provinsi: "Jawa Timur".to_owned(),
            ..AlamatLaporan::default()
        };

        assert_eq!(lama.lengkap(), "Kabupaten Malang, Jawa Timur");
    }

    #[test]
    fn santri_tanpa_kedatangan_berstatus_belum_ada_kedatangan() {
        let buku = buku_daerah("3507", None, &[santri(None, 0), santri(Some(2), 1)]);

        let lembar = &buku.lembar[0];
        assert_eq!(buku.nama_file, "laporan-daerah-3507-semua.xlsx");
        assert_eq!(lembar.kolom.len(), lembar.baris[0].len());
        assert_eq!(lembar.baris[0][9], Sel::teks("Belum ada kedatangan"));
        assert_eq!(lembar.baris[1][9], Sel::teks("Ke-3"));
    }

    #[test]
    fn filter_wajib_minimal_satu_kab_kota() {
        let hasil = FilterDaerah::baru(vec![], &CakupanWilayah::Semua);

        assert_eq!(hasil, Err(FilterDaerahTidakSah::KabkotaKosong));
    }

    #[test]
    fn filter_menolak_kode_selain_kab_kota() {
        let hasil = FilterDaerah::baru(vec![kode("35")], &CakupanWilayah::Semua);

        assert_eq!(hasil, Err(FilterDaerahTidakSah::BukanKabkota));
    }

    #[test]
    fn dpd_hanya_boleh_kab_kota_sendiri() {
        let dpd = CakupanWilayah::Kabkota(kode("3507"));

        let lain = FilterDaerah::baru(vec![kode("3507"), kode("3573")], &dpd);
        let sendiri = FilterDaerah::baru(vec![kode("3507")], &dpd).unwrap();

        assert_eq!(lain, Err(FilterDaerahTidakSah::DiLuarCakupan));
        assert_eq!(sendiri.label(), "3507");
    }

    #[test]
    fn admin_memilih_beberapa_kab_kota_urut_tanpa_ganda() {
        let pilihan = vec![kode("3573"), kode("3507"), kode("3573")];

        let filter = FilterDaerah::baru(pilihan, &CakupanWilayah::Semua).unwrap();

        assert_eq!(filter.kode(), ["3507", "3573"]);
    }
}
