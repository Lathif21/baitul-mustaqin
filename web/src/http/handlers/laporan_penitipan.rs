//! LAP-03, D-88: Admin mengunduh Laporan Penitipan; tanpa periode hanya status loker.

use laravel::db;
use laravel::prelude::*;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::laporan::infrastructure::RepositoriLaporanPenitipanDatabase;
use crate::features::laporan::use_cases::EksporLaporanPenitipan;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::handlers::laporan_pusat::unduhan;
use crate::http::handlers::periode_laporan::{IsianPeriode, PESAN_PERIODE, baca_periode};
use crate::http::konteks::konteks_oleh;

pub async fn ekspor(
    pengguna: Authenticated<Pengguna>,
    Query(isian): Query<IsianPeriode>,
) -> laravel::Result<Response> {
    let Ok(periode) = baca_periode(&isian) else {
        return Ok(Redirect::back()
            .with("galat", PESAN_PERIODE)
            .into_response());
    };
    let ekspor = EksporLaporanPenitipan::new(
        RepositoriLaporanPenitipanDatabase,
        RepositoriLogDatabase,
        konteks_oleh(&pengguna),
    );
    let buku = db::transaction(async |_| Ok(ekspor.jalankan(periode).await?)).await?;
    unduhan(&buku)
}
