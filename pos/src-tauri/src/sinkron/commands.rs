//! Perintah sinkron untuk tampilan: status (OFF-03), pasang perangkat (D-93), sinkron manual,
//! dan daftar perlu ditinjau (OFF-02). Pekerjaan jaringan berjalan di `spawn_blocking`.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::domain::{AksiDitolak, GagalSinkron};
use super::infrastructure::LokalSqlite;
use super::infrastructure::server::{BrankasKeyring, ServerSinkronUreq};
use super::port::{PenyimpananAntrean, PenyimpananPengaturan};
use super::use_cases::{IsianPasang, PasangPerangkat, RingkasanSinkron};
use super::{KeadaanSinkron, putaran};
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};
use crate::jaringan::KlienServer;

/// Indikator yang selalu terlihat: perangkat, online/offline, antrean, sinkron terakhir.
#[derive(Debug, Serialize)]
pub struct StatusSinkron {
    pub nama_perangkat: Option<String>,
    pub is_online: bool,
    pub kode_galat: Option<&'static str>,
    pub jumlah_antrean: u32,
    pub jumlah_perlu_ditinjau: usize,
    pub sinkron_terakhir_at: Option<String>,
}

#[tauri::command]
pub async fn status_sinkron(app: AppHandle) -> Result<StatusSinkron, PesanGalat> {
    let database = &app.state::<KeadaanAplikasi>().database;
    let lokal = LokalSqlite { database };
    let pengaturan = lokal.baca_pengaturan().await?;
    let kode_galat = *app
        .state::<KeadaanSinkron>()
        .kode_terakhir
        .lock()
        .map_err(|_| pesan(&GagalSinkron::Server("status_terkunci".to_owned())))?;
    Ok(StatusSinkron {
        nama_perangkat: pengaturan.as_ref().map(|p| p.perangkat.nama.clone()),
        is_online: pengaturan.is_some() && kode_galat.is_none(),
        kode_galat,
        jumlah_antrean: lokal.jumlah_antrean().await?,
        jumlah_perlu_ditinjau: lokal.perlu_ditinjau().await?.len(),
        sinkron_terakhir_at: pengaturan.and_then(|p| p.sinkron_terakhir_at.map(|w| w.to_string())),
    })
}

/// Token diperiksa ke server lalu disimpan; tarik penuh pertama langsung dijalankan.
#[tauri::command]
pub async fn pasang_perangkat(
    app: AppHandle,
    alamat_server: String,
    token: String,
) -> Result<RingkasanSinkron, PesanGalat> {
    let alamat = alamat_sah(&alamat_server)?;
    let isian = IsianPasang {
        alamat_server: alamat,
        token: token.trim().to_owned(),
    };
    di_latar(app, move |app| {
        let klien = KlienServer::baru(&isian.alamat_server, isian.token.clone());
        let server = ServerSinkronUreq { klien: &klien };
        let lokal = LokalSqlite {
            database: &app.state::<KeadaanAplikasi>().database,
        };
        let pasang = PasangPerangkat::new(&server, &lokal, &BrankasKeyring);
        tauri::async_runtime::block_on(pasang.jalankan(&isian))?;
        putaran(app)
    })
    .await
}

#[tauri::command]
pub async fn sinkronkan_sekarang(app: AppHandle) -> Result<RingkasanSinkron, PesanGalat> {
    di_latar(app, putaran).await
}

#[tauri::command]
pub async fn daftar_perlu_ditinjau(app: AppHandle) -> Result<Vec<AksiDitolak>, PesanGalat> {
    let database = &app.state::<KeadaanAplikasi>().database;
    Ok(LokalSqlite { database }.perlu_ditinjau().await?)
}

/// "Sudah ditinjau di web": Admin membuangnya dari daftar setelah meninjau di web (D-93).
#[tauri::command]
pub async fn sudah_ditinjau(app: AppHandle, aksi_id: String) -> Result<(), PesanGalat> {
    let database = &app.state::<KeadaanAplikasi>().database;
    Ok(LokalSqlite { database }.hapus_tinjauan(&aksi_id).await?)
}

async fn di_latar<F>(app: AppHandle, kerja: F) -> Result<RingkasanSinkron, PesanGalat>
where
    F: FnOnce(&AppHandle) -> Result<RingkasanSinkron, GagalSinkron> + Send + 'static,
{
    let tugas = tauri::async_runtime::spawn_blocking(move || kerja(&app));
    let hasil = tugas
        .await
        .map_err(|_| pesan(&GagalSinkron::Server("tugas_gagal".into())))?;
    hasil.map_err(|galat| pesan(&galat))
}

/// Token perangkat hanya dikirim lewat HTTPS; HTTP hanya untuk server di komputer ini.
fn alamat_sah(alamat: &str) -> Result<String, PesanGalat> {
    let alamat = alamat.trim().trim_end_matches('/');
    let is_https = alamat
        .strip_prefix("https://")
        .is_some_and(|sisa| !sisa.is_empty());
    if is_https || is_lokal(alamat) {
        return Ok(alamat.to_owned());
    }
    Err(PesanGalat {
        kode: "alamat_server_tidak_sah",
        pesan: "Alamat server harus diawali https://.".to_owned(),
    })
}

fn is_lokal(alamat: &str) -> bool {
    let Some(sisa) = alamat.strip_prefix("http://") else {
        return false;
    };
    let host = sisa.split([':', '/']).next().unwrap_or_default();
    matches!(host, "localhost" | "127.0.0.1")
}

pub(crate) fn pesan(galat: &GagalSinkron) -> PesanGalat {
    let pesan = match galat {
        GagalSinkron::TidakTerjangkau => "Server tidak terjangkau. Data tetap tersimpan di pos.",
        GagalSinkron::TokenTidakSah => "Token perangkat tidak sah. Minta token baru di web.",
        GagalSinkron::BelumDipasang => "Perangkat belum dipasang.",
        GagalSinkron::PerangkatBerbeda => "Token ini milik perangkat lain.",
        GagalSinkron::Token(_) => "Token perangkat tidak bisa dibaca dari Windows.",
        GagalSinkron::Foto(_) => "Folder foto tidak bisa dipakai.",
        GagalSinkron::Server(_) | GagalSinkron::Penyimpanan(_) => "Sinkronisasi gagal.",
    };
    PesanGalat {
        kode: galat.kode(),
        pesan: pesan.to_owned(),
    }
}

impl From<GagalSinkron> for PesanGalat {
    fn from(galat: GagalSinkron) -> Self {
        pesan(&galat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_hanya_dikirim_ke_https_atau_komputer_ini() {
        assert_eq!(
            alamat_sah(" https://pos.contoh.test/ ").unwrap().as_str(),
            "https://pos.contoh.test"
        );
        assert!(alamat_sah("http://localhost:8000").is_ok());
        assert!(alamat_sah("http://pos.contoh.test").is_err());
        assert!(alamat_sah("http://localhost.contoh.test").is_err());
        assert!(alamat_sah("https://").is_err());
    }
}
