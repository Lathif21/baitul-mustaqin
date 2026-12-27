//! Perintah scan masuk (KED-01, TTP-01). Waktu dibaca di sini, di tepi; use case menerimanya.

use jiff::Timestamp;
use tauri::{AppHandle, State};

use super::domain::{JenisBarang, KonteksPos};
use super::infrastructure::{PembuatIdUuid, PenyimpananKedatanganSqlite};
use super::use_cases::{
    CatatScanMasuk, HasilCatatMasuk, PeriksaScanMasuk, PermintaanScanMasuk, PilihanMasuk,
    TambahJenisBarang,
};
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};

#[tauri::command]
pub async fn periksa_scan_masuk(
    keadaan: State<'_, KeadaanAplikasi>,
    santri_id: String,
) -> Result<PilihanMasuk, PesanGalat> {
    let penyimpanan = PenyimpananKedatanganSqlite {
        database: &keadaan.database,
    };
    Ok(PeriksaScanMasuk::new(penyimpanan)
        .jalankan(&santri_id, Timestamp::now())
        .await?)
}

#[tauri::command]
pub async fn catat_scan_masuk(
    app: AppHandle,
    keadaan: State<'_, KeadaanAplikasi>,
    permintaan: PermintaanScanMasuk,
) -> Result<HasilCatatMasuk, PesanGalat> {
    let konteks = konteks_login(&app)?;
    let penyimpanan = PenyimpananKedatanganSqlite {
        database: &keadaan.database,
    };
    let catat = CatatScanMasuk::new(penyimpanan, PembuatIdUuid);
    Ok(catat.jalankan(&permintaan, &konteks).await?)
}

#[tauri::command]
pub async fn tambah_jenis_barang(
    app: AppHandle,
    keadaan: State<'_, KeadaanAplikasi>,
    nama: String,
) -> Result<JenisBarang, PesanGalat> {
    let konteks = konteks_login(&app)?;
    let penyimpanan = PenyimpananKedatanganSqlite {
        database: &keadaan.database,
    };
    let tambah = TambahJenisBarang::new(penyimpanan, PembuatIdUuid);
    Ok(tambah.jalankan(&nama, &konteks).await?)
}

/// Aksi perangkat membawa ID Admin yang sedang login (AUTH-06, D-78).
fn konteks_login(app: &AppHandle) -> Result<KonteksPos, PesanGalat> {
    let sesi = crate::akun::sesi_aktif(app)?;
    Ok(KonteksPos {
        pengguna_id: Some(sesi.pengguna_id),
        waktu: Timestamp::now(),
    })
}
