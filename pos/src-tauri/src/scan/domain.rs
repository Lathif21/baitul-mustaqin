//! Isi QR yang dipindai di halaman scan (UI-01). Pembedanya aturan bersama di crate `aturan`
//! (OFF-05), sama persis dengan yang dipakai server.

use aturan::isi_qr::{IsiQr, bedakan_isi_qr};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "jenis", rename_all = "snake_case")]
pub enum IsiScan {
    KartuSantri { nomor_santri: String },
    TandaTerima { kode: String },
    TidakDikenal,
}

pub fn bedakan_isi_scan(isi: &str) -> IsiScan {
    match bedakan_isi_qr(isi) {
        IsiQr::KartuSantri(nomor) => IsiScan::KartuSantri {
            nomor_santri: nomor.to_owned(),
        },
        IsiQr::TandaTerima(kode) => IsiScan::TandaTerima {
            kode: kode.to_owned(),
        },
        IsiQr::TidakDikenal => IsiScan::TidakDikenal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod ui_01_isi_scan {
        use super::*;

        #[test]
        fn nomor_santri_dari_scanner_dikenali_sebagai_kartu() {
            assert_eq!(
                bedakan_isi_scan("2612063507001\r\n"),
                IsiScan::KartuSantri {
                    nomor_santri: "2612063507001".to_owned()
                }
            );
        }

        #[test]
        fn awalan_tt_dikenali_sebagai_tanda_terima() {
            assert_eq!(
                bedakan_isi_scan("TT-AB12CD"),
                IsiScan::TandaTerima {
                    kode: "AB12CD".to_owned()
                }
            );
        }

        #[test]
        fn isi_lain_tidak_dikenal() {
            assert_eq!(bedakan_isi_scan("halo"), IsiScan::TidakDikenal);
        }

        #[test]
        fn hasil_dikirim_ke_tampilan_dengan_kode_jenis() {
            let json = serde_json::to_string(&bedakan_isi_scan("TT-X1")).unwrap();

            assert_eq!(json, r#"{"jenis":"tanda_terima","kode":"X1"}"#);
        }
    }
}
