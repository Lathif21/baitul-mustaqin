//! Updater Tauri ke server yang terpasang (D-98). Alamat server berbeda per pemasangan (D-93),
//! jadi endpoint dan token dipasang saat dipakai, bukan di `tauri.conf.json`; kunci publik
//! penanda tangan ada di sana.

use tauri::{AppHandle, Manager, Url};
use tauri_plugin_updater::{Error as GalatUpdater, Updater, UpdaterExt};

use super::domain::{GagalPembaruan, InfoPembaruan, Penyinkron, SumberPembaruan};
use crate::aplikasi::KeadaanAplikasi;
use crate::jaringan::{GalatToken, baca_token};
use crate::sinkron::infrastructure::LokalSqlite;
use crate::sinkron::port::PenyimpananPengaturan;
use crate::sinkron::putaran;

/// Jalur API pembaruan; `{{...}}` diisi updater Tauri.
const JALUR_PERIKSA: &str = "/api/pos/pembaruan/{{target}}/{{arch}}/{{current_version}}";

pub struct PembaruanTauri {
    pub app: AppHandle,
}

impl SumberPembaruan for &PembaruanTauri {
    async fn periksa(&self) -> Result<Option<InfoPembaruan>, GagalPembaruan> {
        let pembaruan = self.updater().await?.check().await.map_err(galat)?;
        Ok(pembaruan.map(|pembaruan| InfoPembaruan {
            versi: pembaruan.version,
            catatan: pembaruan.body.unwrap_or_default(),
        }))
    }

    async fn pasang(&self) -> Result<(), GagalPembaruan> {
        let pembaruan = self.updater().await?.check().await.map_err(galat)?;
        let pembaruan = pembaruan.ok_or(GagalPembaruan::TidakAdaPembaruan)?;
        pembaruan
            .download_and_install(|_, _| {}, || {})
            .await
            .map_err(galat)
    }
}

impl PembaruanTauri {
    async fn updater(&self) -> Result<Updater, GagalPembaruan> {
        let (alamat, token) = self.server().await?;
        let endpoint = format!("{}{JALUR_PERIKSA}", alamat.trim_end_matches('/'));
        let endpoint = endpoint.parse::<Url>().map_err(|galat| gagal(&galat))?;
        self.app
            .updater_builder()
            .endpoints(vec![endpoint])
            .map_err(galat)?
            .header("Authorization", format!("Bearer {token}"))
            .map_err(galat)?
            .build()
            .map_err(galat)
    }

    async fn server(&self) -> Result<(String, String), GagalPembaruan> {
        let database = &self.app.state::<KeadaanAplikasi>().database;
        let pengaturan = LokalSqlite { database }.baca_pengaturan().await;
        let pengaturan = pengaturan.map_err(|galat| gagal(&galat))?;
        let pengaturan = pengaturan.ok_or(GagalPembaruan::BelumDipasang)?;
        let token = baca_token().map_err(|galat| match galat {
            GalatToken::BelumAda => GagalPembaruan::BelumDipasang,
            GalatToken::Keyring(pesan) => GagalPembaruan::Gagal(pesan),
        })?;
        Ok((pengaturan.alamat_server, token))
    }
}

/// Putaran sinkron biasa di thread latar; hasilnya tidak menghalangi pemasangan.
pub struct SinkronSebelumPasang {
    pub app: AppHandle,
}

impl Penyinkron for &SinkronSebelumPasang {
    async fn sinkronkan(&self) {
        let app = self.app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || putaran(&app)).await;
    }
}

/// Enum galat updater `non_exhaustive`, jadi digolongkan per kelompok; varian lain (dan yang
/// ditambah kelak) menjadi galat umum.
fn galat(galat: GalatUpdater) -> GagalPembaruan {
    if is_jaringan(&galat) {
        GagalPembaruan::TidakTerjangkau
    } else if matches!(galat, GalatUpdater::InsecureTransportProtocol) {
        GagalPembaruan::BukanHttps
    } else if is_tanda_tangan(&galat) {
        GagalPembaruan::TandaTanganTidakSah
    } else {
        gagal(&galat)
    }
}

fn is_jaringan(galat: &GalatUpdater) -> bool {
    matches!(
        galat,
        GalatUpdater::Reqwest(_) | GalatUpdater::Network(_) | GalatUpdater::ReleaseNotFound
    )
}

/// Kunci publik kosong (belum diisi pengurus) juga gagal di sini, jadi tidak ada yang terpasang.
fn is_tanda_tangan(galat: &GalatUpdater) -> bool {
    matches!(
        galat,
        GalatUpdater::Minisign(_)
            | GalatUpdater::Base64(_)
            | GalatUpdater::SignatureUtf8(_)
            | GalatUpdater::MissingSignedVersion
            | GalatUpdater::SignedVersionMismatch { .. }
    )
}

fn gagal(galat: &dyn std::fmt::Display) -> GagalPembaruan {
    GagalPembaruan::Gagal(galat.to_string())
}
