//! Klien HTTP ke API pos server (`/api/pos/`, D-76, D-78) dan token perangkat di Windows
//! Credential Manager (rust.md: token tidak pernah di file atau database). Panggilannya sinkron
//! (ureq), jadi perintah Tauri menjalankannya di thread latar.

use std::time::Duration;

use serde_json::Value;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const LAYANAN_KEYRING: &str = "id.baitulmustaqin.pos";
/// Mengganti nama layanan Credential Manager; tes e2e memakai nama sendiri agar token perangkat
/// asli tidak tertimpa.
const VARIABEL_LAYANAN_KEYRING: &str = "POS_KEYRING_LAYANAN";
const AKUN_KEYRING: &str = "token_perangkat";
const BATAS_WAKTU: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum GalatServer {
    /// Jaringan putus, DNS gagal, atau server tidak menjawab tepat waktu.
    #[error("server tidak terjangkau")]
    TidakTerjangkau,
    /// Token dicabut atau salah (401 `token_tidak_sah`).
    #[error("token perangkat tidak sah")]
    TokenTidakSah,
    #[error("server menolak ({status}): {kode}")]
    Ditolak { status: u16, kode: String },
    #[error("jawaban server tidak terbaca")]
    IsiTidakTerbaca,
}

#[derive(Debug, thiserror::Error)]
pub enum GalatToken {
    #[error("token perangkat belum disimpan")]
    BelumAda,
    #[error("penyimpanan kredensial Windows gagal: {0}")]
    Keyring(String),
}

/// Satu server dan token perangkatnya.
pub struct KlienServer {
    alamat: String,
    token: String,
    agent: Agent,
}

impl KlienServer {
    pub fn baru(alamat: &str, token: String) -> Self {
        Self {
            alamat: alamat.trim_end_matches('/').to_owned(),
            token,
            agent: agent(BATAS_WAKTU),
        }
    }

    /// Batas lebih pendek untuk panggilan yang ditunggu Admin di layar, misalnya login dan
    /// tarik santri sebelum scan; tanpa jaringan, pos cepat beralih ke salinan lokal.
    pub fn dengan_batas_waktu(mut self, batas: Duration) -> Self {
        self.agent = agent(batas);
        self
    }

    pub fn get_json(&self, jalur: &str, query: &[(&str, &str)]) -> Result<Value, GalatServer> {
        let mut permintaan = self
            .agent
            .get(self.url(jalur))
            .header("Authorization", self.bearer());
        for (nama, nilai) in query {
            permintaan = permintaan.query(*nama, *nilai);
        }
        baca_json(permintaan.call())
    }

    pub fn post_json(&self, jalur: &str, isi: &Value) -> Result<Value, GalatServer> {
        let permintaan = self
            .agent
            .post(self.url(jalur))
            .header("Authorization", self.bearer());
        baca_json(permintaan.send_json(isi))
    }

    /// Isi biner, misalnya foto santri; 404 berarti tidak ada atau tidak boleh (PRIV-06).
    pub fn get_biner(&self, jalur: &str) -> Result<Option<Vec<u8>>, GalatServer> {
        let jawaban = self
            .agent
            .get(self.url(jalur))
            .header("Authorization", self.bearer());
        let mut jawaban = jawaban.call().map_err(|_| GalatServer::TidakTerjangkau)?;
        match jawaban.status().as_u16() {
            404 => Ok(None),
            200 => Ok(Some(
                jawaban
                    .body_mut()
                    .read_to_vec()
                    .map_err(|_| GalatServer::IsiTidakTerbaca)?,
            )),
            status => Err(galat_status(status, &Value::Null)),
        }
    }

    fn url(&self, jalur: &str) -> String {
        format!("{}/api/pos{jalur}", self.alamat)
    }

    fn bearer(&self) -> String {
        format!("Bearer {}", self.token)
    }
}

/// TLS sistem operasi dengan akar sertifikatnya; status 4xx/5xx dibaca sebagai jawaban.
fn agent(batas: Duration) -> Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .timeout_global(Some(batas))
        .build()
        .into()
}

fn baca_json(
    hasil: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<Value, GalatServer> {
    let mut jawaban = hasil.map_err(|_| GalatServer::TidakTerjangkau)?;
    let status = jawaban.status().as_u16();
    let isi: Value = jawaban.body_mut().read_json().unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        return Ok(isi);
    }
    Err(galat_status(status, &isi))
}

fn galat_status(status: u16, isi: &Value) -> GalatServer {
    let kode = isi["kode"].as_str().unwrap_or("").to_owned();
    match status {
        401 => GalatServer::TokenTidakSah,
        _ => GalatServer::Ditolak { status, kode },
    }
}

pub fn simpan_token(token: &str) -> Result<(), GalatToken> {
    entri()?
        .set_password(token)
        .map_err(|galat| GalatToken::Keyring(galat.to_string()))
}

pub fn baca_token() -> Result<String, GalatToken> {
    match entri()?.get_password() {
        Ok(token) => Ok(token),
        Err(keyring::Error::NoEntry) => Err(GalatToken::BelumAda),
        Err(galat) => Err(GalatToken::Keyring(galat.to_string())),
    }
}

fn entri() -> Result<keyring::Entry, GalatToken> {
    let layanan = std::env::var(VARIABEL_LAYANAN_KEYRING);
    let layanan = layanan.as_deref().unwrap_or(LAYANAN_KEYRING);
    keyring::Entry::new(layanan, AKUN_KEYRING)
        .map_err(|galat| GalatToken::Keyring(galat.to_string()))
}
