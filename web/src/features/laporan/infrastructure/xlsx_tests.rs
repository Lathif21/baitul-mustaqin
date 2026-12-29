use std::io::Cursor;
use std::time::{Duration, SystemTime};

use calamine::{Data, Reader, Xlsx};

use super::*;
use crate::bersama::Tanggal;

fn buku() -> Buku {
    Buku {
        nama_file: "uji.xlsx".to_owned(),
        lembar: vec![Lembar {
            nama: "Daftar",
            kolom: vec!["Nama", "Jumlah", "Masuk", "Lahir", "Keluar"],
            baris: vec![vec![
                Sel::teks("Santri Contoh"),
                Sel::Angka(3),
                // 2026-12-13T01:15:00Z = 08.15 WIB.
                Sel::Waktu(SystemTime::UNIX_EPOCH + Duration::from_secs(1_797_124_500)),
                Sel::Tanggal(Tanggal::dari(2001, 2, 3).unwrap()),
                Sel::Kosong,
            ]],
        }],
    }
}

mod lap_ekspor_xlsx {
    use super::*;

    #[test]
    fn menulis_lembar_dengan_judul_kolom_dan_sel_dalam_wib() {
        let isi = tulis_xlsx(&buku()).unwrap();

        let mut file: Xlsx<_> = Xlsx::new(Cursor::new(isi)).unwrap();
        let lembar = file.worksheet_range("Daftar").unwrap();
        let baris: Vec<Vec<Data>> = lembar.rows().map(<[Data]>::to_vec).collect();
        assert_eq!(baris[0][0], Data::String("Nama".to_owned()));
        assert_eq!(baris[1][0], Data::String("Santri Contoh".to_owned()));
        assert_eq!(baris[1][1], Data::Float(3.0));
        assert_eq!(baris[1][2], Data::String("13-12-2026 08:15".to_owned()));
        assert_eq!(baris[1][3], Data::String("03-02-2001".to_owned()));
    }
}
