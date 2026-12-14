//! Retensi aksi perangkat di PostgreSQL (D-84). Aksi diterima dihitung dari `created_at` (indeks
//! `(status, created_at)`), aksi ditinjau dari `ditinjau_at`.

use std::time::SystemTime;

use laravel::db;

use crate::bersama::GalatPenyimpanan;
use crate::features::sinkron::domain::{RepositoriRetensiAksi, UMUR_AKSI_BULAN};
use crate::waktu::ke_timestamp;

#[derive(Clone, Copy)]
pub struct RepositoriRetensiAksiDatabase;

impl RepositoriRetensiAksi for RepositoriRetensiAksiDatabase {
    async fn hapus_yang_kedaluwarsa(&self, sekarang: SystemTime) -> Result<u64, GalatPenyimpanan> {
        let sekarang = ke_timestamp(sekarang).map_err(GalatPenyimpanan::dari)?;
        let bulan = i32::try_from(UMUR_AKSI_BULAN).unwrap_or(i32::MAX);
        db::query!(
            "DELETE FROM aksi_perangkat
             WHERE (status = 'diterima' AND created_at < {sekarang}::timestamptz
                        - make_interval(months => {bulan}))
                OR (status = 'ditinjau' AND ditinjau_at < {sekarang}::timestamptz
                        - make_interval(months => {bulan}))"
        )
        .delete()
        .await
        .map_err(GalatPenyimpanan::dari)
    }
}
