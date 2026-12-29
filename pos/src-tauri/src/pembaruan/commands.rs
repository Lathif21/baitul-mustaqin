//! Perintah pembaruan untuk spanduk di tampilan (OP-15, D-98). Pesan Indonesia dibuat di sini.

use tauri::AppHandle;

use super::domain::GagalPembaruan;
use super::infrastructure::{PembaruanTauri, SinkronSebelumPasang};
use super::use_cases::{PasangPembaruan, PeriksaPembaruan, StatusPembaruan};
use crate::aplikasi::PesanGalat;

#[tauri::command]
pub async fn periksa(app: AppHandle) -> Result<StatusPembaruan, PesanGalat> {
    let sumber = PembaruanTauri { app };
    Ok(PeriksaPembaruan::new(&sumber).jalankan().await?)
}

/// Di Windows aplikasi ditutup installer lalu dibuka lagi; jawaban hanya sampai bila gagal.
#[tauri::command]
pub async fn pasang(app: AppHandle) -> Result<(), PesanGalat> {
    let penyinkron = SinkronSebelumPasang { app: app.clone() };
    let sumber = PembaruanTauri { app };
    let pasang = PasangPembaruan::new(&sumber, &penyinkron);
    Ok(pasang.jalankan().await?)
}

impl From<GagalPembaruan> for PesanGalat {
    fn from(galat: GagalPembaruan) -> Self {
        Self {
            kode: galat.kode(),
            pesan: pesan(&galat).to_owned(),
        }
    }
}

fn pesan(galat: &GagalPembaruan) -> &'static str {
    match galat {
        GagalPembaruan::BelumDipasang => "Perangkat belum dipasang.",
        GagalPembaruan::TidakTerjangkau => "Server tidak terjangkau. Coba lagi saat online.",
        GagalPembaruan::BukanHttps => "Pembaruan hanya bisa lewat alamat server https.",
        GagalPembaruan::TandaTanganTidakSah => {
            "Installer pembaruan tidak sah dan tidak dipasang. Hubungi Admin pusat."
        }
        GagalPembaruan::TidakAdaPembaruan => "Aplikasi sudah versi terbaru.",
        GagalPembaruan::Gagal(_) => "Pembaruan gagal. Coba lagi nanti.",
    }
}
