use super::*;
use crate::features::nik::domain::Nik;

fn hari_ini() -> Tanggal {
    Tanggal::dari(2026, 12, 6).unwrap()
}

fn data() -> DataSantriDiubah {
    DataSantriDiubah {
        nama: " Ahmad Sintetis Baru ".to_owned(),
        jenis_kelamin: JenisKelamin::L,
        tempat_lahir: "Malang".to_owned(),
        tanggal_lahir: Tanggal::dari(1999, 3, 12).unwrap(),
        pekerjaan: Some(" ".to_owned()),
        no_hp: "0812-3456-7890".to_owned(),
        email: None,
        foto: None,
    }
}

fn santri() -> SantriUntukUbah {
    SantriUntukUbah {
        jenis_kelamin: JenisKelamin::L,
        nik: None,
        is_kedatangan_aktif: false,
        foto_path: Some("foto-santri/lama.jpg".to_owned()),
    }
}

/// Header PNG minimal: tanda tangan, panjang chunk, "IHDR", lebar, tinggi.
fn png(lebar: u32, tinggi: u32) -> Vec<u8> {
    let mut isi = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    isi.extend_from_slice(b"IHDR");
    isi.extend_from_slice(&lebar.to_be_bytes());
    isi.extend_from_slice(&tinggi.to_be_bytes());
    isi
}

fn kode(galat: &[GalatBidang]) -> Vec<(BidangSantri, &'static str)> {
    galat.iter().map(|g| (g.bidang, g.kode)).collect()
}

mod d_100_ubah_data_santri {
    use super::*;

    #[test]
    fn isian_yang_sah_dirapikan() {
        let sah = periksa_ubahan(&data(), &santri(), hari_ini()).unwrap();

        assert_eq!(sah.nama, "Ahmad Sintetis Baru");
        assert_eq!(sah.kontak.no_hp.nilai(), "081234567890");
        assert_eq!(sah.pekerjaan, None);
    }

    #[test]
    fn isian_wajib_dan_kontak_diperiksa_seperti_pendaftaran() {
        let mut data = data();
        data.nama = " ".to_owned();
        data.no_hp = "12".to_owned();

        let galat = periksa_ubahan(&data, &santri(), hari_ini()).unwrap_err();

        assert_eq!(
            kode(&galat),
            [
                (BidangSantri::Nama, "nama_wajib"),
                (BidangSantri::NoHp, "no_hp_tidak_valid"),
            ]
        );
    }

    #[test]
    fn jenis_kelamin_tidak_bisa_diubah_selama_kedatangan_aktif() {
        let mut data = data();
        data.jenis_kelamin = JenisKelamin::P;
        let santri = SantriUntukUbah {
            is_kedatangan_aktif: true,
            ..santri()
        };

        let galat = periksa_ubahan(&data, &santri, hari_ini()).unwrap_err();

        assert_eq!(
            kode(&galat),
            [(
                BidangSantri::JenisKelamin,
                "jenis_kelamin_saat_kedatangan_aktif"
            )]
        );
    }

    #[test]
    fn tanggal_lahir_dan_jenis_kelamin_harus_cocok_dengan_nik() {
        let mut data = data();
        data.jenis_kelamin = JenisKelamin::P;
        data.tanggal_lahir = Tanggal::dari(1999, 3, 13).unwrap();
        let santri = SantriUntukUbah {
            nik: Some(Nik::dari("3507011203990001").unwrap()),
            ..santri()
        };

        let galat = periksa_ubahan(&data, &santri, hari_ini()).unwrap_err();

        assert_eq!(
            kode(&galat),
            [
                (BidangSantri::TanggalLahir, "nik_tanggal_lahir_tidak_cocok"),
                (BidangSantri::JenisKelamin, "nik_jenis_kelamin_tidak_cocok"),
            ]
        );
    }

    #[test]
    fn foto_baru_diperiksa_3_4() {
        let mut data = data();
        data.foto = Some(png(600, 600));

        let galat = periksa_ubahan(&data, &santri(), hari_ini()).unwrap_err();

        assert_eq!(kode(&galat), [(BidangSantri::Foto, "foto_bukan_3_4")]);
    }

    #[test]
    fn isi_tidak_tampil_di_debug() {
        assert_eq!(format!("{:?}", data()), "DataSantriDiubah(..)");
    }
}
