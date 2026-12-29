//! Pembacaan kolom yang sama di beberapa laporan.

use std::time::SystemTime;

use laravel::db::AnyRow;
use laravel::time::Timestamp;

use crate::features::santri::domain::JenisKelamin;
use crate::waktu::ke_waktu_sistem;

pub fn jenis_kelamin(baris: &AnyRow) -> laravel::Result<JenisKelamin> {
    let kode: String = baris.try_get("jenis_kelamin")?;
    JenisKelamin::dari_kode(&kode).ok_or_else(|| laravel::Error::msg("jenis kelamin tak dikenal"))
}

pub fn waktu_opsional(baris: &AnyRow, kolom: &str) -> laravel::Result<Option<SystemTime>> {
    let waktu: Option<Timestamp> = baris.try_get(kolom)?;
    Ok(waktu.map(ke_waktu_sistem))
}

/// Kolom `jumlah_kedatangan_sebelumnya`; null = belum diisi.
pub fn sebelumnya(baris: &AnyRow) -> laravel::Result<Option<u32>> {
    let jumlah: Option<i32> = baris.try_get("jumlah_kedatangan_sebelumnya")?;
    Ok(jumlah.map(u32::try_from).transpose()?)
}
