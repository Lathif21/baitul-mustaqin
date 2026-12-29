//! Sidik kunci santri yang datanya dihapus (D-103) di tabel `kunci_santri_dihapus`. HMAC-SHA256
//! berkunci kunci aplikasi: tanpa kunci itu sidik tidak bisa dicocokkan dengan tebakan nama dan
//! tanggal lahir. Mengganti kunci aplikasi membuat sidik lama tidak cocok lagi.

use hmac::{Hmac, KeyInit, Mac};
use laravel::db;
use sha2::Sha256;

use crate::bersama::GalatPenyimpanan;
use crate::features::santri::domain::{KunciSantriLama, RepositoriKunciDihapus, isi_sidik};

pub struct RepositoriKunciDihapusDatabase;

impl RepositoriKunciDihapus for RepositoriKunciDihapusDatabase {
    async fn simpan(&self, kunci: &KunciSantriLama) -> Result<(), GalatPenyimpanan> {
        let sidik = sidik(kunci)?;
        db::query!(
            "INSERT INTO kunci_santri_dihapus (sidik) VALUES (decode({sidik}, 'hex'))
             ON CONFLICT (sidik) DO NOTHING"
        )
        .insert()
        .await
        .map(drop)
        .map_err(GalatPenyimpanan::dari)
    }

    async fn is_dihapus(&self, kunci: &KunciSantriLama) -> Result<bool, GalatPenyimpanan> {
        let sidik = sidik(kunci)?;
        let ada: Option<bool> = db::query!(
            "SELECT EXISTS (SELECT 1 FROM kunci_santri_dihapus
                            WHERE sidik = decode({sidik}, 'hex'))"
        )
        .scalar()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        Ok(ada.unwrap_or_default())
    }
}

/// Sidik dalam bentuk hex untuk dikirim sebagai parameter teks.
fn sidik(kunci: &KunciSantriLama) -> Result<String, GalatPenyimpanan> {
    let kunci_aplikasi = laravel::config().app.key.clone();
    let kunci_aplikasi = kunci_aplikasi.filter(|isi| !isi.is_empty());
    let kunci_aplikasi = kunci_aplikasi.ok_or_else(|| GalatPenyimpanan::dari("APP_KEY kosong"))?;
    let mut mac = Hmac::<Sha256>::new_from_slice(kunci_aplikasi.as_bytes())
        .map_err(|galat| GalatPenyimpanan::dari(galat.to_string()))?;
    mac.update(isi_sidik(kunci).as_bytes());
    let hasil = mac.finalize().into_bytes();
    Ok(hasil.iter().map(|byte| format!("{byte:02x}")).collect())
}
