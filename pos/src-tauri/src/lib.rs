//! Inti Rust aplikasi pos (Tauri 2). Tampilan Vue hanya memanggil perintah di `*/commands.rs`;
//! aturan bisnis ada di Rust dan di crate `aturan` yang sama dengan server (D-49, OFF-05).

pub mod akun;
pub mod aplikasi;
pub mod enkripsi;
pub mod jaringan;
pub mod kedatangan;
pub mod pembaruan;
pub mod penyimpanan;
pub mod santri;
pub mod scan;
pub mod sinkron;
pub mod tanda_terima;
#[cfg(test)]
mod tes;

use std::error::Error;
use std::sync::Mutex;

use tauri::{App, Manager};

use aplikasi::KeadaanAplikasi;

const NAMA_DATABASE: &str = "pos.sqlite3";

/// Menjalankan jendela aplikasi; dipanggil dari `main.rs`.
pub fn jalankan() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(pembaruan::plugin())
        .plugin(enkripsi::plugin())
        .setup(siapkan_keadaan)
        .invoke_handler(perintah())
        .run(tauri::generate_context!())
}

/// Semua perintah Tauri yang boleh dipanggil tampilan.
fn perintah() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        aplikasi::commands::status_aplikasi,
        santri::commands::cari_santri,
        scan::commands::pindai,
        kedatangan::commands::periksa_scan_masuk,
        kedatangan::commands::catat_scan_masuk,
        kedatangan::commands::tambah_jenis_barang,
        kedatangan::commands::periksa_scan_keluar,
        kedatangan::commands::cocokkan_pengambilan,
        kedatangan::commands::catat_scan_keluar,
        tanda_terima::commands::cetak_tanda_terima,
        akun::commands::masuk,
        akun::commands::keluar,
        akun::commands::sesi_saat_ini,
        sinkron::commands::status_sinkron,
        sinkron::commands::pasang_perangkat,
        sinkron::commands::sinkronkan_sekarang,
        sinkron::commands::daftar_perlu_ditinjau,
        sinkron::commands::sudah_ditinjau,
    ]
}

/// Membuka database lokal di folder data aplikasi sebelum jendela pertama dipakai.
fn siapkan_keadaan(app: &mut App) -> Result<(), Box<dyn Error>> {
    let folder = aplikasi::folder_data(app.handle())?;
    std::fs::create_dir_all(&folder)?;
    let koneksi = penyimpanan::infrastructure::buka(&folder.join(NAMA_DATABASE))?;
    app.manage(KeadaanAplikasi {
        database: Mutex::new(koneksi),
    });
    app.manage(akun::KeadaanAkun::default());
    app.manage(sinkron::KeadaanSinkron::default());
    sinkron::mulai_latar(app.handle().clone());
    Ok(())
}
