use std::path::Path;

use super::*;

mod d_99_status_bitlocker {
    use super::*;

    #[test]
    fn aktif_saat_terlindungi_sedang_mengenkripsi_atau_terkunci() {
        for nilai in [1, 3, 6] {
            assert_eq!(
                StatusBitLocker::dari_nilai(Some(nilai)),
                StatusBitLocker::Aktif
            );
        }
    }

    #[test]
    fn tidak_aktif_saat_mati_ditangguhkan_atau_tanpa_enkripsi() {
        for nilai in [0, 2, 4, 5, 8] {
            assert_eq!(
                StatusBitLocker::dari_nilai(Some(nilai)),
                StatusBitLocker::TidakAktif
            );
        }
    }

    #[test]
    fn tidak_diketahui_saat_nilai_tidak_terbaca_atau_asing() {
        assert_eq!(
            StatusBitLocker::dari_nilai(None),
            StatusBitLocker::TidakDiketahui
        );
        assert_eq!(
            StatusBitLocker::dari_nilai(Some(7)),
            StatusBitLocker::TidakDiketahui
        );
    }

    #[test]
    fn spanduk_hanya_untuk_drive_yang_pasti_tidak_terenkripsi() {
        assert!(StatusBitLocker::TidakAktif.is_perlu_peringatan());
        assert!(!StatusBitLocker::Aktif.is_perlu_peringatan());
        assert!(!StatusBitLocker::TidakDiketahui.is_perlu_peringatan());
    }
}

mod d_99_huruf_drive {
    use super::*;

    #[test]
    fn membaca_huruf_drive_folder_data() {
        let folder = Path::new(r"d:\Users\admin\AppData\Roaming\pos");
        assert_eq!(huruf_drive(folder), Some('D'));
    }

    #[test]
    fn membaca_huruf_drive_jalur_verbatim() {
        assert_eq!(huruf_drive(Path::new(r"\\?\C:\data")), Some('C'));
    }

    #[test]
    fn tanpa_huruf_drive_untuk_jalur_jaringan_atau_unix() {
        assert_eq!(huruf_drive(Path::new(r"\\server\bagi\pos")), None);
        assert_eq!(huruf_drive(Path::new("/home/admin/pos")), None);
    }
}
