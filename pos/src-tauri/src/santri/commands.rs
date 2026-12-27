use tauri::State;

use super::domain::{HasilCari, KataKunciSantri, KataKunciTidakSah};
use super::infrastructure::RepositoriSantriSqlite;
use super::use_cases::CariSantri;
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};

/// SAN-03: cari santri di salinan lokal dengan nomor santri, atau nama dan tanggal lahir.
#[tauri::command]
pub async fn cari_santri(
    keadaan: State<'_, KeadaanAplikasi>,
    kata: String,
    tanggal_lahir: Option<String>,
) -> Result<HasilCari, PesanGalat> {
    let kata = KataKunciSantri::dari(&kata, tanggal_lahir.as_deref()).map_err(pesan_kata_kunci)?;
    let repositori = RepositoriSantriSqlite {
        database: &keadaan.database,
    };
    Ok(CariSantri::new(repositori).jalankan(&kata).await?)
}

fn pesan_kata_kunci(galat: KataKunciTidakSah) -> PesanGalat {
    let pesan = match galat {
        KataKunciTidakSah::TerlaluPendek => "Ketik minimal 2 huruf nama.",
        KataKunciTidakSah::TanggalLahirWajib => "Isi tanggal lahir untuk mencari dengan nama.",
        KataKunciTidakSah::TanggalLahirTidakSah => "Tanggal lahir tidak sah.",
        KataKunciTidakSah::NikHanyaDiWeb => "NIK tidak ada di aplikasi pos. Cari NIK lewat web.",
    };
    PesanGalat {
        kode: galat.kode(),
        pesan: pesan.to_owned(),
    }
}
