//! Login Admin di aplikasi pos (AUTH-06, OP-13, D-93). Sesi aktif disimpan di state Tauri, bukan
//! di disk; setiap aksi perangkat mengambil `pengguna_id` darinya.

pub mod commands;
pub mod domain;
pub mod infrastructure;
pub mod use_cases;

use std::sync::Mutex;

use jiff::Timestamp;
use tauri::{AppHandle, Manager};

use crate::aplikasi::PesanGalat;
use domain::SesiPos;

#[derive(Default)]
pub struct KeadaanAkun {
    pub sesi: Mutex<Option<SesiPos>>,
}

/// Admin yang sedang masuk, untuk `pengguna_id` setiap aksi perangkat.
pub fn sesi_aktif(app: &AppHandle) -> Result<SesiPos, PesanGalat> {
    sesi_berlaku(&app.state::<KeadaanAkun>(), Timestamp::now())
}

/// Sesi yang masih berlaku; tanpa sesi, atau setelah 12 jam, aksi ditolak `belum_masuk`.
pub fn sesi_berlaku(keadaan: &KeadaanAkun, sekarang: Timestamp) -> Result<SesiPos, PesanGalat> {
    let sesi = keadaan.sesi.lock().map_err(|_| belum_masuk())?;
    sesi.clone()
        .filter(|sesi| sesi.is_berlaku(sekarang))
        .ok_or_else(belum_masuk)
}

fn belum_masuk() -> PesanGalat {
    PesanGalat {
        kode: "belum_masuk",
        pesan: "Sesi berakhir. Masuk lagi dengan akun Admin.".to_owned(),
    }
}
