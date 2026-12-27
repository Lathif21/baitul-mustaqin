use std::io;
use std::sync::Mutex;

use jiff::Timestamp;

use super::*;
use crate::tanda_terima::domain::DataTandaTerima;
use crate::tes::selesaikan;

fn data() -> DataTandaTerima {
    DataTandaTerima {
        kode: "TT-ABCD2345".into(),
        nomor_santri: Some("2612063507001".into()),
        nama: "Santri Uji".into(),
        loker_kode: "PA-001".into(),
        barang: vec![],
        dititipkan_at: Timestamp::UNIX_EPOCH,
    }
}

struct SumberPalsu(Option<DataTandaTerima>);

impl SumberTandaTerima for SumberPalsu {
    async fn tanda_terima(
        &self,
        _santri_id: &str,
    ) -> Result<Option<DataTandaTerima>, GalatPenyimpanan> {
        Ok(self.0.clone())
    }
}

/// Mencatat kode yang dicetak, atau gagal seperti printer mati.
#[derive(Default)]
struct PrinterPalsu {
    tercetak: Mutex<Vec<String>>,
    is_mati: bool,
}

impl PrinterStruk for &PrinterPalsu {
    async fn cetak(&self, data: &DataTandaTerima) -> Result<(), GalatPrinter> {
        if self.is_mati {
            return Err(io::Error::from(io::ErrorKind::NotFound).into());
        }
        self.tercetak.lock().unwrap().push(data.kode.clone());
        Ok(())
    }
}

mod ttp_02_cetak_tanda_terima {
    use super::*;

    #[test]
    fn penitipan_aktif_dicetak_ke_printer() {
        let printer = PrinterPalsu::default();

        let cetak = CetakTandaTerima::new(SumberPalsu(Some(data())), &printer);
        selesaikan(cetak.jalankan("s1")).unwrap();

        assert_eq!(*printer.tercetak.lock().unwrap(), ["TT-ABCD2345"]);
    }

    #[test]
    fn tanpa_penitipan_aktif_tidak_ada_yang_dicetak() {
        let printer = PrinterPalsu::default();

        let cetak = CetakTandaTerima::new(SumberPalsu(None), &printer);
        let hasil = selesaikan(cetak.jalankan("s1"));

        assert!(matches!(hasil, Err(GagalCetak::TidakAdaPenitipanAktif)));
        assert!(printer.tercetak.lock().unwrap().is_empty());
    }

    #[test]
    fn printer_mati_dilaporkan_sebagai_galat_printer() {
        let printer = PrinterPalsu {
            is_mati: true,
            ..PrinterPalsu::default()
        };

        let cetak = CetakTandaTerima::new(SumberPalsu(Some(data())), &printer);
        let hasil = selesaikan(cetak.jalankan("s1"));

        assert!(matches!(hasil, Err(GagalCetak::Printer(_))));
    }
}
