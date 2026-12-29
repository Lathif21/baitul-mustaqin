//! Penulis `.xlsx` (D-88): satu lembar kerja per lembar laporan, judul kolom tebal dan dibekukan.
//! Waktu dan tanggal ditulis sebagai teks WIB agar tidak bergeser zona di Excel.

use rust_xlsxwriter::{Format, Workbook, Worksheet, XlsxError};

use crate::features::laporan::domain::{Buku, Lembar, Sel};
use crate::waktu::ke_teks_wib;

pub fn tulis_xlsx(buku: &Buku) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    for lembar in &buku.lembar {
        tulis_lembar(workbook.add_worksheet(), lembar)?;
    }
    workbook.save_to_buffer().map_err(galat)
}

fn tulis_lembar(sheet: &mut Worksheet, lembar: &Lembar) -> laravel::Result<()> {
    sheet.set_name(lembar.nama).map_err(galat)?;
    let tebal = Format::new().set_bold();
    for (kolom, judul) in (0u16..).zip(&lembar.kolom) {
        sheet
            .write_string_with_format(0, kolom, *judul, &tebal)
            .map_err(galat)?;
    }
    for (baris, isi) in (1u32..).zip(&lembar.baris) {
        for (kolom, sel) in (0u16..).zip(isi) {
            tulis_sel(sheet, (baris, kolom), sel)?;
        }
    }
    sheet.set_freeze_panes(1, 0).map_err(galat)?;
    sheet.autofit();
    Ok(())
}

fn tulis_sel(sheet: &mut Worksheet, (baris, kolom): (u32, u16), sel: &Sel) -> laravel::Result<()> {
    let hasil = match sel {
        Sel::Teks(teks) => sheet.write_string(baris, kolom, teks),
        Sel::Angka(angka) => sheet.write_number(baris, kolom, *angka as f64),
        Sel::Waktu(waktu) => sheet.write_string(baris, kolom, ke_teks_wib(*waktu)?),
        Sel::Tanggal(tanggal) => sheet.write_string(baris, kolom, teks_tanggal(*tanggal)),
        Sel::Kosong => return Ok(()),
    };
    hasil.map(drop).map_err(galat)
}

fn teks_tanggal(tanggal: crate::bersama::Tanggal) -> String {
    let (tahun, bulan, hari) = (tanggal.tahun(), tanggal.bulan(), tanggal.hari());
    format!("{hari:02}-{bulan:02}-{tahun:04}")
}

fn galat(galat: XlsxError) -> laravel::Error {
    laravel::Error::msg(format!("file laporan gagal ditulis: {galat}"))
}

#[cfg(test)]
#[path = "xlsx_tests.rs"]
mod tests;
