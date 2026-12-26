//! LAP-01, D-88: Admin mengunduh Laporan Pusat untuk satu minggu atau satu bulan.

use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::laporan::domain::Buku;
use crate::features::laporan::infrastructure::{RepositoriLaporanPusatDatabase, tulis_xlsx};
use crate::features::laporan::use_cases::EksporLaporanPusat;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::handlers::periode_laporan::{IsianPeriode, PESAN_PERIODE, baca_periode};
use crate::http::konteks::konteks_oleh;

pub async fn ekspor(
    pengguna: Authenticated<Pengguna>,
    Query(isian): Query<IsianPeriode>,
) -> laravel::Result<Response> {
    let Ok(Some(periode)) = baca_periode(&isian) else {
        return Ok(Redirect::back()
            .with("galat", PESAN_PERIODE)
            .into_response());
    };
    let ekspor = EksporLaporanPusat::new(
        RepositoriLaporanPusatDatabase,
        RepositoriLogDatabase,
        konteks_oleh(&pengguna),
    );
    let buku = db::transaction(async |_| Ok(ekspor.jalankan(periode).await?)).await?;
    unduhan(&buku)
}

/// File `.xlsx` dari isi laporan, dengan nama file tanpa data pribadi.
pub fn unduhan(buku: &Buku) -> laravel::Result<Response> {
    Ok(Download::new(buku.nama_file.clone(), tulis_xlsx(buku)?).into_response())
}
