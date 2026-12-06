use super::*;
use crate::features::santri::domain::{IsianDomisili, JenisKelamin};
use crate::features::wilayah::domain::KodeWilayah;

fn hari_ini() -> Tanggal {
    Tanggal::dari(2026, 12, 6).unwrap()
}

fn data() -> DataSantriBaru {
    DataSantriBaru {
        nama: " Ahmad Sintetis ".to_owned(),
        jenis_kelamin: JenisKelamin::L,
        tempat_lahir: "Malang".to_owned(),
        tanggal_lahir: Tanggal::dari(1999, 3, 12).unwrap(),
        nik: "3507011203990001".to_owned(),
        no_hp: "0812-3456-7890".to_owned(),
        email: None,
        pekerjaan: Some("  ".to_owned()),
        jumlah_kedatangan_sebelumnya: None,
        domisili: IsianDomisili {
            kode_desa: KodeWilayah::dari("3507012001").unwrap(),
            alamat_detail: Some("Jl. Contoh 1".to_owned()),
            rt: Some("1".to_owned()),
            rw: Some("002".to_owned()),
        },
        persetujuan: true,
        foto: Vec::new(),
    }
}

fn bidang(galat: &[GalatBidang]) -> Vec<(BidangSantri, &'static str)> {
    galat.iter().map(|g| (g.bidang, g.kode)).collect()
}

mod san_01_isian_santri {
    use super::*;

    #[test]
    fn merapikan_isian_yang_sah() {
        let isian = periksa_isian(&data(), hari_ini()).unwrap();

        assert_eq!(isian.nama, "Ahmad Sintetis");
        assert_eq!(isian.kontak.no_hp.nilai(), "081234567890");
        assert_eq!(isian.pekerjaan, None);
    }

    #[test]
    fn menolak_tanpa_persetujuan() {
        let data = DataSantriBaru {
            persetujuan: false,
            ..data()
        };

        let galat = periksa_isian(&data, hari_ini()).unwrap_err();

        assert_eq!(
            bidang(&galat),
            [(BidangSantri::Persetujuan, "persetujuan_wajib")]
        );
    }

    #[test]
    fn menyebut_setiap_isian_yang_salah_sekaligus() {
        let data = DataSantriBaru {
            nama: " ".to_owned(),
            tempat_lahir: String::new(),
            tanggal_lahir: Tanggal::dari(2026, 12, 7).unwrap(),
            no_hp: "021-123".to_owned(),
            email: Some("santri@".to_owned()),
            ..data()
        };

        let galat = periksa_isian(&data, hari_ini()).unwrap_err();

        let harapan = [
            (BidangSantri::Nama, "nama_wajib"),
            (BidangSantri::TempatLahir, "tempat_lahir_wajib"),
            (BidangSantri::TanggalLahir, "tanggal_lahir_di_masa_depan"),
            (BidangSantri::NoHp, "no_hp_tidak_valid"),
            (BidangSantri::Email, "email_tidak_valid"),
        ];
        assert_eq!(bidang(&galat), harapan);
    }

    #[test]
    fn rt_dan_rw_hanya_angka_paling_banyak_3_digit() {
        let mut data = data();
        data.domisili.rt = Some("12a".to_owned());
        data.domisili.rw = Some("1234".to_owned());

        let galat = periksa_isian(&data, hari_ini()).unwrap_err();

        let harapan = [
            (BidangSantri::Rt, "rt_tidak_valid"),
            (BidangSantri::Rw, "rw_tidak_valid"),
        ];
        assert_eq!(bidang(&galat), harapan);
    }
}
