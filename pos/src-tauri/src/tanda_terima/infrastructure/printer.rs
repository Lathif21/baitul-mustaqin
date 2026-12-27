//! Printer struk yang dibagikan di Windows (OP-12): byte ESC/POS ditulis ke `\\localhost\STRUK`
//! seperti berkas, jadi tidak butuh crate tambahan maupun `unsafe`. Jalur lain bisa diatur lewat
//! variabel lingkungan `PRINTER_TANDA_TERIMA` di komputer pos.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::escpos::susun;
use crate::tanda_terima::domain::{DataTandaTerima, GalatPrinter, PrinterStruk};

const JALUR_BAWAAN: &str = r"\\localhost\STRUK";
const VARIABEL_JALUR: &str = "PRINTER_TANDA_TERIMA";

pub struct PrinterBerbagi {
    pub jalur: PathBuf,
}

impl PrinterBerbagi {
    /// Jalur dari `PRINTER_TANDA_TERIMA`, atau printer berbagi `STRUK` di komputer ini.
    pub fn dari_lingkungan() -> Self {
        let jalur = std::env::var_os(VARIABEL_JALUR).map_or(JALUR_BAWAAN.into(), PathBuf::from);
        Self { jalur }
    }
}

impl PrinterStruk for PrinterBerbagi {
    /// Printer berbagi yang mati atau lambat bisa menahan penulisan, jadi ditulis di utas blocking
    /// agar jendela tidak membeku.
    async fn cetak(&self, data: &DataTandaTerima) -> Result<(), GalatPrinter> {
        let (jalur, struk) = (self.jalur.clone(), susun(data));
        tauri::async_runtime::spawn_blocking(move || tulis(&jalur, &struk))
            .await
            .map_err(|galat| GalatPrinter(std::io::Error::other(galat.to_string())))?
    }
}

fn tulis(jalur: &Path, struk: &[u8]) -> Result<(), GalatPrinter> {
    let mut printer = OpenOptions::new().write(true).open(jalur)?;
    printer.write_all(struk)?;
    Ok(printer.flush()?)
}
