//! Riwayat Kamar (LAP-04, KMR-02, D-87): penghuni kamar pada waktu atau rentang yang sama dengan
//! halaman riwayat.

use crate::features::kedatangan::domain::PenghuniKamar;

use super::buku::{Buku, Lembar, Sel};

const KOLOM: [&str; 6] = [
    "Kamar",
    "Nomor santri",
    "Nama",
    "Kab/kota",
    "Waktu masuk",
    "Waktu keluar",
];

pub fn buku_riwayat_kamar(nomor_kamar: &str, label: &str, penghuni: &[PenghuniKamar]) -> Buku {
    let baris = penghuni
        .iter()
        .map(|satu| baris(nomor_kamar, satu))
        .collect();
    Buku {
        nama_file: format!(
            "riwayat-kamar-{}-{label}.xlsx",
            aman_untuk_file(nomor_kamar)
        ),
        lembar: vec![Lembar {
            nama: "Riwayat Kamar",
            kolom: KOLOM.to_vec(),
            baris,
        }],
    }
}

fn baris(nomor_kamar: &str, satu: &PenghuniKamar) -> Vec<Sel> {
    vec![
        Sel::teks(nomor_kamar),
        Sel::teks_atau_kosong(satu.nomor_santri.clone()),
        Sel::teks(satu.nama.clone()),
        Sel::teks(satu.nama_kabkota.clone()),
        Sel::Waktu(satu.waktu_masuk),
        Sel::waktu_atau_kosong(satu.waktu_keluar),
    ]
}

/// Nomor kamar diketik Admin; selain huruf, angka, dan `-` diganti `_` agar aman di nama file.
fn aman_untuk_file(teks: &str) -> String {
    let aman = |huruf: char| huruf.is_ascii_alphanumeric() || huruf == '-';
    teks.chars()
        .map(|huruf| if aman(huruf) { huruf } else { '_' })
        .collect()
}

#[cfg(test)]
#[path = "riwayat_kamar_tests.rs"]
mod tests;
