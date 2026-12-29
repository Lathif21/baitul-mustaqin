//! Membaca kolom dari baris JSON API tarik. Kolom yang hilang menjadi NULL, sehingga constraint
//! lokal yang menolaknya.

use jiff::Timestamp;
use serde_json::Value;

pub fn teks<'a>(baris: &'a Value, kolom: &str) -> Option<&'a str> {
    baris[kolom].as_str()
}

pub fn angka(baris: &Value, kolom: &str) -> Option<i64> {
    baris[kolom].as_i64()
}

pub fn is_benar(baris: &Value, kolom: &str) -> bool {
    baris[kolom].as_bool().unwrap_or(false)
}

/// Waktu server (zona apa pun) disimpan sebagai RFC 3339 UTC, sama dengan tulisan lokal.
pub fn waktu(baris: &Value, kolom: &str) -> Option<String> {
    let waktu: Timestamp = teks(baris, kolom)?.parse().ok()?;
    Some(waktu.to_string())
}
