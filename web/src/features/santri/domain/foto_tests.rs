use super::*;

/// Header PNG minimal: tanda tangan, panjang chunk, "IHDR", lebar, tinggi.
fn png(lebar: u32, tinggi: u32) -> Vec<u8> {
    let mut isi = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    isi.extend_from_slice(b"IHDR");
    isi.extend_from_slice(&lebar.to_be_bytes());
    isi.extend_from_slice(&tinggi.to_be_bytes());
    isi
}

/// JPEG minimal: SOI, segmen APP0 kosong, lalu SOF0 berisi tinggi dan lebar.
fn jpeg(lebar: u16, tinggi: u16) -> Vec<u8> {
    let mut isi = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
    isi.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
    isi.extend_from_slice(&tinggi.to_be_bytes());
    isi.extend_from_slice(&lebar.to_be_bytes());
    isi
}

mod foto_02_ukuran_foto {
    use super::*;

    #[test]
    fn membaca_ukuran_dari_header_png_dan_jpeg() {
        assert_eq!(
            ukuran_gambar(&png(600, 800)),
            Some(UkuranGambar {
                lebar: 600,
                tinggi: 800
            })
        );
        assert_eq!(
            ukuran_gambar(&jpeg(450, 600)),
            Some(UkuranGambar {
                lebar: 450,
                tinggi: 600
            })
        );
        assert_eq!(ukuran_gambar(b"bukan gambar"), None);
    }

    #[test]
    fn menerima_rasio_3_4_setinggi_400_sampai_800_px() {
        for (lebar, tinggi) in [(600, 800), (300, 400), (451, 600)] {
            assert!(
                periksa_foto(&png(lebar, tinggi)).is_ok(),
                "{lebar}x{tinggi}"
            );
        }
    }

    #[test]
    fn menolak_foto_yang_bukan_3_4_terlalu_besar_atau_terlalu_kecil() {
        let kasus = [
            (png(800, 800), "foto_bukan_3_4"),
            (png(675, 900), "foto_terlalu_besar"),
            (png(225, 300), "foto_terlalu_kecil"),
            (b"bukan gambar".to_vec(), "foto_tidak_terbaca"),
        ];
        for (isi, kode) in kasus {
            assert_eq!(periksa_foto(&isi).unwrap_err().kode(), kode);
        }
    }
}
