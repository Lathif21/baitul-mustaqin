//! Perintah scan masuk dan keluar (KED-01, KED-02, TTP-01, TTP-03).
//! Waktu dibaca di sini, di tepi; use case menerimanya.

use jiff::Timestamp;
use tauri::{AppHandle, State};

use super::domain::{JenisBarang, KonfirmasiPengambilan, KonteksPos};
use super::infrastructure::{PembuatIdUuid, PenyimpananKedatanganSqlite};
use super::use_cases::{
    CatatScanKeluar, CatatScanMasuk, HasilCatatKeluar, HasilCatatMasuk, PeriksaScanKeluar,
    PeriksaScanMasuk, PermintaanScanKeluar, PermintaanScanMasuk, PilihanKeluar, PilihanMasuk,
    TambahJenisBarang,
};
use crate::aplikasi::{KeadaanAplikasi, PesanGalat};

#[tauri::command]
pub async fn periksa_scan_masuk(
    app: AppHandle,
    keadaan: State<'_, KeadaanAplikasi>,
    santri_id: String,
) -> Result<PilihanMasuk, PesanGalat> {
    crate::sinkron::tarik_santri_sebelum_scan(&app, &santri_id).await;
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

#[tauri::command]
pub async fn periksa_scan_keluar(
    app: AppHandle,
    keadaan: State<'_, KeadaanAplikasi>,
    santri_id: String,
) -> Result<PilihanKeluar, PesanGalat> {
    crate::sinkron::tarik_santri_sebelum_scan(&app, &santri_id).await;
    let penyimpanan = PenyimpananKedatanganSqlite {
        database: &keadaan.database,
    };
    Ok(PeriksaScanKeluar::new(penyimpanan)
        .jalankan(&santri_id, Timestamp::now())
        .await?)
}

#[tauri::command]
pub async fn cocokkan_pengambilan(
    keadaan: State<'_, KeadaanAplikasi>,
    santri_id: String,
    konfirmasi: KonfirmasiPengambilan,
) -> Result<(), PesanGalat> {
    let penyimpanan = PenyimpananKedatanganSqlite {
        database: &keadaan.database,
    };
    let periksa = PeriksaScanKeluar::new(penyimpanan);
    Ok(periksa.cocokkan(&santri_id, &konfirmasi).await?)
}

#[tauri::command]
pub async fn catat_scan_keluar(
    app: AppHandle,
    keadaan: State<'_, KeadaanAplikasi>,
    permintaan: PermintaanScanKeluar,
) -> Result<HasilCatatKeluar, PesanGalat> {
    let konteks = konteks_login(&app)?;
    let penyimpanan = PenyimpananKedatanganSqlite {
        database: &keadaan.database,
    };
    let catat = CatatScanKeluar::new(penyimpanan, PembuatIdUuid);
    Ok(catat.jalankan(&permintaan, &konteks).await?)
}

/// Aksi perangkat membawa ID Admin yang sedang login (AUTH-06, D-78).
fn konteks_login(app: &AppHandle) -> Result<KonteksPos, PesanGalat> {
    let sesi = crate::akun::sesi_aktif(app)?;
    Ok(KonteksPos {
        pengguna_id: Some(sesi.pengguna_id),
        waktu: Timestamp::now(),
    })
}
