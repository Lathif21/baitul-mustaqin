//! Struk tanda terima sebagai perintah ESC/POS (TTP-02). Lebar 32 kolom muat di kertas 58 maupun
//! 80 mm selama spesifikasi printer belum ada (OP-12). Teks dibatasi ASCII karena halaman
//! kode printer struk berbeda-beda.

use jiff::Timestamp;
use jiff::tz::Offset;

use crate::tanda_terima::domain::DataTandaTerima;

pub const LEBAR: usize = 32;

const INISIALISASI: [u8; 2] = [0x1B, 0x40];
const TENGAH: [u8; 3] = [0x1B, 0x61, 0x01];
const KIRI: [u8; 3] = [0x1B, 0x61, 0x00];
const TEBAL: [u8; 3] = [0x1B, 0x45, 0x01];
const TIPIS: [u8; 3] = [0x1B, 0x45, 0x00];
const MAJU_4_BARIS: [u8; 3] = [0x1B, 0x64, 0x04];
const POTONG: [u8; 4] = [0x1D, 0x56, 0x42, 0x00];
const WIB: Offset = Offset::constant(7);

pub fn susun(data: &DataTandaTerima) -> Vec<u8> {
    let mut struk = Vec::from(INISIALISASI);
    for bagian in [
        &TENGAH[..],
        &TEBAL,
        b"TANDA TERIMA PENITIPAN\n",
        &TIPIS,
        &KIRI,
    ] {
        struk.extend_from_slice(bagian);
    }
    for baris in identitas(data).iter().chain(&daftar_barang(data)) {
        struk.extend_from_slice(baris.as_bytes());
        struk.push(b'\n');
    }
    struk.extend_from_slice(&TENGAH);
    struk.extend(qr(&data.kode));
    struk.extend_from_slice(format!("{}\n", ascii(&data.kode)).as_bytes());
    struk.extend_from_slice(&MAJU_4_BARIS);
    struk.extend_from_slice(&POTONG);
    struk
}

fn identitas(data: &DataTandaTerima) -> Vec<String> {
    let nomor = data.nomor_santri.as_deref().unwrap_or("-");
    let mut baris = bungkus("Nama : ", &ascii(&data.nama), "       ");
    baris.insert(0, format!("Nomor: {nomor}"));
    baris.push(format!("Loker: {}", ascii(&data.loker_kode)));
    baris.push(format!("Waktu: {}", waktu_wib(data.dititipkan_at)));
    baris.push("-".repeat(LEBAR));
    baris
}

fn daftar_barang(data: &DataTandaTerima) -> Vec<String> {
    let mut baris = Vec::new();
    for barang in &data.barang {
        let judul = format!("{} x {}", barang.jumlah, ascii(&barang.jenis));
        baris.extend(bungkus("", &judul, "    "));
        if let Some(keterangan) = &barang.keterangan {
            baris.extend(bungkus("  ", &ascii(keterangan), "  "));
        }
    }
    baris.push("-".repeat(LEBAR));
    baris
}

/// QR model 2, modul 6 titik, koreksi galat M, berisi persis kode tanda terima.
fn qr(kode: &str) -> Vec<u8> {
    let isi = ascii(kode).into_bytes();
    let panjang = u16::try_from(isi.len() + 3)
        .unwrap_or(u16::MAX)
        .to_le_bytes();
    let mut perintah = vec![0x1D, 0x28, 0x6B, 0x04, 0x00, 0x31, 0x41, 0x32, 0x00];
    perintah.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x43, 0x06]);
    perintah.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x45, 0x31]);
    perintah.extend_from_slice(&[0x1D, 0x28, 0x6B, panjang[0], panjang[1], 0x31, 0x50, 0x30]);
    perintah.extend(isi);
    perintah.extend_from_slice(&[0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x51, 0x30]);
    perintah
}

fn waktu_wib(waktu: Timestamp) -> String {
    format!("{} WIB", WIB.to_datetime(waktu).strftime("%d-%m-%Y %H:%M"))
}

/// Huruf di luar ASCII cetak menjadi `?`; karakter kendali dibuang agar tidak menjadi perintah.
pub fn ascii(teks: &str) -> String {
    teks.chars()
        .filter(|huruf| !huruf.is_control())
        .map(|huruf| if huruf.is_ascii() { huruf } else { '?' })
        .collect()
}

/// Memecah teks per kata menjadi baris selebar [`LEBAR`]: baris pertama diawali `awal`, baris
/// berikutnya `lanjutan`. Teks sudah ASCII, jadi panjang byte sama dengan jumlah kolom.
fn bungkus(awal: &str, teks: &str, lanjutan: &str) -> Vec<String> {
    let mut hasil = Vec::new();
    let mut baris = awal.to_owned();
    let mut is_kosong = true;
    for kata in pecah_kata(teks, LEBAR - awal.len().max(lanjutan.len())) {
        if !is_kosong && baris.len() + 1 + kata.len() > LEBAR {
            hasil.push(std::mem::replace(&mut baris, lanjutan.to_owned()));
            is_kosong = true;
        }
        if !is_kosong {
            baris.push(' ');
        }
        baris.push_str(&kata);
        is_kosong = false;
    }
    hasil.push(baris);
    hasil
}

/// Kata yang lebih panjang dari `maks` dipotong agar tetap muat satu baris.
fn pecah_kata(teks: &str, maks: usize) -> Vec<String> {
    let mut hasil = Vec::new();
    for kata in teks.split_whitespace() {
        let huruf: Vec<char> = kata.chars().collect();
        hasil.extend(
            huruf
                .chunks(maks.max(1))
                .map(|potong| potong.iter().collect()),
        );
    }
    hasil
}

#[cfg(test)]
#[path = "escpos_tests.rs"]
mod tests;
