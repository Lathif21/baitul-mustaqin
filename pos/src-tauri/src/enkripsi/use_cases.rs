//! Memeriksa BitLocker drive folder data pos saat aplikasi dibuka (D-99).

use std::path::Path;

use super::domain::{PembacaBitLocker, StatusBitLocker, huruf_drive};

pub fn periksa_bitlocker(folder: &Path, pembaca: &impl PembacaBitLocker) -> StatusBitLocker {
    let nilai = huruf_drive(folder).and_then(|drive| pembaca.baca(drive));
    StatusBitLocker::dari_nilai(nilai)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    struct PembacaPalsu {
        nilai: Option<u32>,
        drive_dibaca: Cell<Option<char>>,
    }

    impl PembacaBitLocker for PembacaPalsu {
        fn baca(&self, drive: char) -> Option<u32> {
            self.drive_dibaca.set(Some(drive));
            self.nilai
        }
    }

    fn pembaca(nilai: Option<u32>) -> PembacaPalsu {
        PembacaPalsu {
            nilai,
            drive_dibaca: Cell::new(None),
        }
    }

    mod d_99_periksa_bitlocker {
        use super::*;

        #[test]
        fn membaca_drive_folder_data() {
            let pembaca = pembaca(Some(2));
            let status = periksa_bitlocker(Path::new(r"E:\pos"), &pembaca);
            assert_eq!(status, StatusBitLocker::TidakAktif);
            assert_eq!(pembaca.drive_dibaca.get(), Some('E'));
        }

        #[test]
        fn tidak_diketahui_tanpa_huruf_drive() {
            let pembaca = pembaca(Some(1));
            let status = periksa_bitlocker(Path::new("/data/pos"), &pembaca);
            assert_eq!(status, StatusBitLocker::TidakDiketahui);
            assert_eq!(pembaca.drive_dibaca.get(), None);
        }
    }
}
