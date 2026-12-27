//! Perintah login pos (AUTH-06, OP-13, D-93). Login online memakai server terpasang; tanpa
//! jaringan, salinan verifikasi lokal yang dipakai. Sesi hanya ada di memori aplikasi.

use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::domain::{GagalMasukPos, PercobaanMasuk, SesiPos};
use super::infrastructure::{HashArgon2, RepositoriSesiLokalSqlite, ServerMasukUreq};
use super::use_cases::MasukPos;
use super::{KeadaanAkun, belum_masuk};
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};
use crate::sinkron::klien_server;

/// Login online yang tidak dijawab dalam 5 detik dianggap offline.
const BATAS_LOGIN: Duration = Duration::from_secs(5);

/// Sesi yang ditampilkan: tanpa ID pengguna, karena tampilan tidak membutuhkannya.
#[derive(Debug, Serialize)]
pub struct InfoSesi {
    pub nama_tampilan: String,
    pub berakhir_at: String,
    pub is_offline: bool,
}

#[tauri::command]
pub async fn masuk(
    app: AppHandle,
    username: String,
    password: String,
) -> Result<InfoSesi, PesanGalat> {
    let percobaan = PercobaanMasuk::baru(&username, password, Timestamp::now());
    let penghubung = app.clone();
    let tugas =
        tauri::async_runtime::spawn_blocking(move || jalankan_masuk(&penghubung, &percobaan));
    let sesi = tugas
        .await
        .map_err(|_| pesan_masuk(&GagalMasukPos::Hash))??;
    let info = info(&sesi);
    *app.state::<KeadaanAkun>()
        .sesi
        .lock()
        .map_err(|_| belum_masuk())? = Some(sesi);
    Ok(info)
}

#[tauri::command]
pub fn keluar(app: AppHandle) -> Result<(), PesanGalat> {
    *app.state::<KeadaanAkun>()
        .sesi
        .lock()
        .map_err(|_| belum_masuk())? = None;
    Ok(())
}

/// Sesi yang masih berlaku, atau `None` bila layar login perlu ditampilkan.
#[tauri::command]
pub fn sesi_saat_ini(app: AppHandle) -> Option<InfoSesi> {
    super::sesi_aktif(&app).ok().as_ref().map(info)
}

/// Memblokir (HTTP dan argon2), jadi berjalan di `spawn_blocking`. Perangkat yang belum
/// dipasang tidak bisa login, karena tanpa server tidak ada akun yang bisa diperiksa.
fn jalankan_masuk(app: &AppHandle, percobaan: &PercobaanMasuk) -> Result<SesiPos, PesanGalat> {
    let database = &app.state::<KeadaanAplikasi>().database;
    let klien = klien_server(database)?.dengan_batas_waktu(BATAS_LOGIN);
    let masuk = MasukPos::new(
        ServerMasukUreq { klien: &klien },
        RepositoriSesiLokalSqlite { database },
        HashArgon2,
    );
    tauri::async_runtime::block_on(masuk.jalankan(percobaan)).map_err(|galat| pesan_masuk(&galat))
}

fn info(sesi: &SesiPos) -> InfoSesi {
    InfoSesi {
        nama_tampilan: sesi.nama_tampilan.clone(),
        berakhir_at: sesi.berakhir_at.to_string(),
        is_offline: sesi.is_offline,
    }
}

fn pesan_masuk(galat: &GagalMasukPos) -> PesanGalat {
    let pesan = match galat {
        GagalMasukPos::KredensialSalah => "Username atau password salah.",
        GagalMasukPos::Terkunci => "Terlalu banyak percobaan gagal. Coba lagi dalam 15 menit.",
        GagalMasukPos::BelumBisaOffline => {
            "Server tidak terjangkau dan akun ini belum login online di perangkat ini dalam 7 hari \
             terakhir."
        }
        GagalMasukPos::Server(_) => "Server menolak login. Coba lagi atau hubungi Admin.",
        GagalMasukPos::Hash | GagalMasukPos::Penyimpanan(_) => {
            "Login gagal karena database lokal bermasalah."
        }
    };
    PesanGalat {
        kode: galat.kode(),
        pesan: pesan.to_owned(),
    }
}
