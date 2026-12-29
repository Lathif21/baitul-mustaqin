//! Pembaca lembar kerja `.xls` dan `.xlsx` dengan calamine (IMP-01, D-64).

use std::io::Cursor;

use calamine::{Data, Reader, open_workbook_auto_from_rs};

use crate::bersama::Tanggal;
use crate::features::impor::domain::{LembarTidakTerbaca, PembacaLembar, Sel};

/// Nomor seri Excel untuk 1 Januari 1970 (sistem tanggal 1900).
const SERI_EXCEL_EPOCH: f64 = 25_569.0;

/// Nomor seri di luar rentang ini bukan tanggal yang masuk akal (sekitar tahun 1900–9999).
const SERI_EXCEL_MAKS: f64 = 2_958_465.0;

pub struct PembacaLembarCalamine;

impl PembacaLembar for PembacaLembarCalamine {
    /// Hanya lembar kerja pertama yang dibaca.
    fn baca(&self, isi: &[u8]) -> Result<Vec<Vec<Sel>>, LembarTidakTerbaca> {
        let mut buku = open_workbook_auto_from_rs(Cursor::new(isi.to_vec()))
            .map_err(|_| LembarTidakTerbaca::BukanLembarKerja)?;
        let lembar = buku
            .worksheet_range_at(0)
            .ok_or(LembarTidakTerbaca::TanpaLembar)?
            .map_err(|_| LembarTidakTerbaca::BukanLembarKerja)?;
        Ok(lembar
            .rows()
            .map(|baris| baris.iter().map(sel_dari).collect())
            .collect())
    }
}

fn sel_dari(data: &Data) -> Sel {
    match data {
        Data::Int(angka) => Sel::Teks(angka.to_string()),
        Data::Float(angka) => Sel::Angka(*angka),
        Data::String(teks) | Data::DateTimeIso(teks) | Data::DurationIso(teks) => {
            Sel::Teks(teks.clone())
        }
        Data::Bool(nilai) => Sel::Teks(nilai.to_string()),
        Data::DateTime(waktu) => tanggal_dari_seri(waktu.as_f64()),
        Data::Error(_) | Data::Empty => Sel::Kosong,
    }
}

/// Bagian jam dari nomor seri diabaikan; hanya tanggalnya yang dipakai.
fn tanggal_dari_seri(seri: f64) -> Sel {
    if !(1.0..=SERI_EXCEL_MAKS).contains(&seri) {
        return Sel::Kosong;
    }
    // Rentang di atas menjamin hasilnya muat di i64; `as` pada f64 juga jenuh, tidak meluap.
    let hari = (seri.floor() - SERI_EXCEL_EPOCH) as i64;
    Sel::Tanggal(Tanggal::dari_hari_sejak_epoch(hari))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imp_01_nomor_seri_excel_menjadi_tanggal() {
        let tanggal = Tanggal::dari(2010, 3, 15).unwrap();
        assert_eq!(tanggal_dari_seri(40_252.75), Sel::Tanggal(tanggal));
        assert_eq!(tanggal_dari_seri(-5.0), Sel::Kosong);
    }

    #[test]
    fn imp_01_file_yang_bukan_lembar_kerja_ditolak() {
        let hasil = PembacaLembarCalamine.baca(b"bukan file excel");
        assert_eq!(hasil, Err(LembarTidakTerbaca::BukanLembarKerja));
    }

    #[test]
    fn imp_01_file_xlsx_sintetis_terbaca_dengan_sel_tanggal() {
        let isi = include_bytes!("../../../../../fixtures/impor/data-lama-sintetis.xlsx");
        let lembar = PembacaLembarCalamine.baca(isi).unwrap();
        assert_eq!(lembar.len(), 11);
        assert_eq!(lembar[0][1], Sel::Teks("Ahmad Karangan".to_owned()));
        let lahir = Tanggal::dari(1999, 3, 12).unwrap();
        assert_eq!(lembar[0][4], Sel::Tanggal(lahir));
        assert_eq!(lembar[0][7], Sel::Angka(3.0));
        assert!(lembar[2].iter().all(|sel| *sel == Sel::Kosong));
    }
}
