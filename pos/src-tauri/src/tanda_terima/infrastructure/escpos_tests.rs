use jiff::Timestamp;

use super::*;
use crate::tanda_terima::domain::BarangTercetak;

fn data() -> DataTandaTerima {
    DataTandaTerima {
        kode: "TT-ABCD2345".into(),
        nomor_santri: Some("2612063507001".into()),
        nama: "Santri Uji Dengan Nama Yang Cukup Panjang Sekali".into(),
        loker_kode: "PA-001".into(),
        barang: vec![BarangTercetak {
            jenis: "Ponsel".into(),
            jumlah: 2,
            keterangan: Some("hitam".into()),
        }],
        dititipkan_at: "2026-12-01T01:05:00Z".parse::<Timestamp>().unwrap(),
    }
}

/// Baris teks struk di antara judul dan QR.
fn baris_teks(data: &DataTandaTerima) -> Vec<String> {
    [identitas(data), daftar_barang(data)].concat()
}

fn mengandung(bytes: &[u8], cari: &[u8]) -> bool {
    bytes.windows(cari.len()).any(|jendela| jendela == cari)
}

mod ttp_02_tata_letak_struk {
    use super::*;

    #[test]
    fn struk_dimulai_inisialisasi_dan_diakhiri_potong_kertas() {
        let bytes = susun(&data());

        assert!(bytes.starts_with(&[0x1B, 0x40]));
        assert!(bytes.ends_with(&[0x1D, 0x56, 0x42, 0x00]));
    }

    #[test]
    fn qr_berisi_persis_kode_tanda_terima() {
        let bytes = susun(&data());

        let mut simpan_qr = vec![0x1D, 0x28, 0x6B, 14, 0x00, 0x31, 0x50, 0x30];
        simpan_qr.extend_from_slice(b"TT-ABCD2345");
        assert!(mengandung(&bytes, &simpan_qr));
        assert!(mengandung(
            &bytes,
            &[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x51, 0x30]
        ));
    }

    #[test]
    fn isi_struk_lengkap_dengan_waktu_wib() {
        let baris = baris_teks(&data());

        for harapan in [
            "Nomor: 2612063507001",
            "Loker: PA-001",
            "Waktu: 01-12-2026 08:05 WIB",
        ] {
            assert!(
                baris.iter().any(|b| b == harapan),
                "tidak ada baris {harapan}"
            );
        }
        assert!(baris.iter().any(|b| b == "2 x Ponsel"));
        assert!(baris.iter().any(|b| b == "  hitam"));
    }

    #[test]
    fn setiap_baris_muat_32_kolom() {
        let baris = baris_teks(&data());

        assert!(baris.iter().all(|b| b.chars().count() <= LEBAR));
        assert!(baris.iter().any(|b| b.starts_with("Nama : Santri Uji")));
    }

    #[test]
    fn huruf_di_luar_ascii_diganti_tanda_tanya() {
        assert_eq!(ascii("Siti Ḥafṣah\u{7}"), "Siti ?af?ah");
    }
}
