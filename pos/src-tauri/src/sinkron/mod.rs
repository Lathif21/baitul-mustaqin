//! Sinkronisasi pos dengan server (OFF-02, OFF-03, PRIV-06, D-93). Putaran berjalan di thread
//! latar tiap 1 menit saat online dan dicoba lagi tiap 15 detik saat offline; tombol manual dan
//! pemasangan memakai putaran yang sama. Panggilan HTTP sinkron (ureq), jadi tidak pernah
//! berjalan di thread tampilan.

pub mod commands;
pub mod domain;
pub mod infrastructure;
pub mod port;
pub mod use_cases;

use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use jiff::Timestamp;
use tauri::{AppHandle, Manager};

use crate::aplikasi::KeadaanAplikasi;
use crate::jaringan::{GalatToken, KlienServer, baca_token};
use domain::GagalSinkron;
use infrastructure::LokalSqlite;
use infrastructure::folder::FolderFotoDisk;
use infrastructure::server::ServerSinkronUreq;
use port::PenyimpananPengaturan;
use use_cases::{RingkasanSinkron, Sinkronkan, TarikSantri};

const JEDA_ONLINE: Duration = Duration::from_secs(60);
const JEDA_OFFLINE: Duration = Duration::from_secs(15);
const BATAS_TARIK_SANTRI: Duration = Duration::from_secs(3);
const FOLDER_FOTO: &str = "foto";

/// Satu putaran sekaligus; hasil terakhirnya untuk indikator status (OFF-03).
#[derive(Default)]
pub struct KeadaanSinkron {
    putaran: Mutex<()>,
    pub kode_terakhir: Mutex<Option<&'static str>>,
}

/// Thread latar yang menyinkronkan sepanjang aplikasi terbuka.
pub fn mulai_latar(app: AppHandle) {
    thread::spawn(move || {
        loop {
            let jeda = match putaran(&app) {
                Ok(_) => JEDA_ONLINE,
                Err(_) => JEDA_OFFLINE,
            };
            thread::sleep(jeda);
        }
    });
}

/// Satu putaran sinkron; memblokir, jadi dipanggil dari thread latar atau `spawn_blocking`.
pub fn putaran(app: &AppHandle) -> Result<RingkasanSinkron, GagalSinkron> {
    let keadaan = app.state::<KeadaanSinkron>();
    let _giliran = keadaan
        .putaran
        .lock()
        .map_err(|_| GagalSinkron::Server("putaran_terkunci".to_owned()))?;
    let hasil = jalankan_putaran(app);
    if let Ok(mut kode) = keadaan.kode_terakhir.lock() {
        *kode = hasil.as_ref().err().map(GagalSinkron::kode);
    }
    hasil
}

fn jalankan_putaran(app: &AppHandle) -> Result<RingkasanSinkron, GagalSinkron> {
    let database = &app.state::<KeadaanAplikasi>().database;
    let klien = klien_server(database)?;
    let folder = FolderFotoDisk {
        folder: folder_foto(app)?,
    };
    let server = ServerSinkronUreq { klien: &klien };
    let lokal = LokalSqlite { database };
    let sinkronkan = Sinkronkan::new(&server, &lokal, &folder);
    tauri::async_runtime::block_on(sinkronkan.jalankan(Timestamp::now()))
}

/// OFF-03: dipanggil sebelum pengecekan scan; tanpa jaringan atau belum dipasang, scan tetap
/// memakai salinan lokal, jadi galat jaringan tidak diteruskan.
pub async fn tarik_santri_sebelum_scan(app: &AppHandle, santri_id: &str) {
    let (app, santri_id) = (app.clone(), santri_id.to_owned());
    let tugas = tauri::async_runtime::spawn_blocking(move || {
        let database = &app.state::<KeadaanAplikasi>().database;
        let Ok(klien) = klien_server(database) else {
            return;
        };
        let klien = klien.dengan_batas_waktu(BATAS_TARIK_SANTRI);
        let server = ServerSinkronUreq { klien: &klien };
        let lokal = LokalSqlite { database };
        let tarik = TarikSantri::new(&server, &lokal);
        let _ = tauri::async_runtime::block_on(tarik.jalankan(&santri_id));
    });
    let _ = tugas.await;
}

/// Klien ke server yang terpasang, dengan token dari Windows Credential Manager.
pub fn klien_server(database: &Mutex<rusqlite::Connection>) -> Result<KlienServer, GagalSinkron> {
    let lokal = LokalSqlite { database };
    let pengaturan = tauri::async_runtime::block_on(lokal.baca_pengaturan())?;
    let pengaturan = pengaturan.ok_or(GagalSinkron::BelumDipasang)?;
    let token = baca_token().map_err(|galat| match galat {
        GalatToken::BelumAda => GagalSinkron::BelumDipasang,
        GalatToken::Keyring(pesan) => GagalSinkron::Token(pesan),
    })?;
    Ok(KlienServer::baru(&pengaturan.alamat_server, token))
}

fn folder_foto(app: &AppHandle) -> Result<std::path::PathBuf, GagalSinkron> {
    let data = crate::aplikasi::folder_data(app);
    let data = data.map_err(|galat| GagalSinkron::Foto(galat.to_string()))?;
    Ok(data.join(FOLDER_FOTO))
}
