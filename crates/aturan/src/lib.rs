//! Aturan bersama server dan aplikasi pos (D-49, OFF-05): satu implementasi, diuji dengan
//! `fixtures/aturan/`. Rust murni tanpa Laravel, Tauri, SQLite, maupun jam sistem: waktu selalu
//! datang sebagai argumen.

pub mod isi_qr;
pub mod jeda;
pub mod kedatangan;
pub mod loker;
pub mod scan_masuk;
pub mod wib;
