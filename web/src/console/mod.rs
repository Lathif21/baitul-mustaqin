//! Perintah CLI aplikasi (`web <perintah>`) dan jadwal tugas, ditemukan otomatis oleh Laravel
//! Rust.

pub mod akun;
pub mod log;

use laravel::schedule::{self, Schedule};

/// Scheduler memakai UTC: 19.00 UTC adalah 02.00 WIB (D-56).
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(log::hapus_log_kedaluwarsa)
        .name("hapus-log-kedaluwarsa")
        .daily_at("19:00")
        .on_one_runner();
}
