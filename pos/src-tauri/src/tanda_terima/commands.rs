//! Perintah cetak (ulang) tanda terima (TTP-02). Pesan Indonesia dibuat di sini, di tepi.

use tauri::State;

use super::infrastructure::{PrinterBerbagi, SumberTandaTerimaSqlite};
use super::use_cases::{CetakTandaTerima, GagalCetak};
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};

#[tauri::command]
pub async fn cetak_tanda_terima(
    keadaan: State<'_, KeadaanAplikasi>,
    santri_id: String,
) -> Result<(), PesanGalat> {
    let sumber = SumberTandaTerimaSqlite {
        database: &keadaan.database,
    };
    let cetak = CetakTandaTerima::new(sumber, PrinterBerbagi::dari_lingkungan());
    Ok(cetak.jalankan(&santri_id).await?)
}

impl From<GagalCetak> for PesanGalat {
    fn from(galat: GagalCetak) -> Self {
        let (kode, pesan) = match galat {
            GagalCetak::TidakAdaPenitipanAktif => (
                "tidak_ada_penitipan_aktif",
                "Santri ini tidak punya penitipan aktif.",
            ),
            GagalCetak::Printer(_) => (
                "printer_tidak_tersedia",
                "Printer struk tidak bisa dipakai. Pastikan printer menyala dan dibagikan \
                 dengan nama STRUK, lalu cetak ulang.",
            ),
            GagalCetak::Penyimpanan(galat) => return galat.into(),
        };
        Self {
            kode,
            pesan: pesan.to_owned(),
        }
    }
}
