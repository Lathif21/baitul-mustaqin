//! LAP-02, D-88: Laporan Daerah untuk Admin dan DPD. Kab/kota di luar wilayah DPD mendapat 404
//! (AUTH-03).

use laravel::db;
use laravel::prelude::*;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::laporan::domain::{FilterDaerah, FilterDaerahTidakSah};
use crate::features::laporan::infrastructure::RepositoriLaporanDaerahDatabase;
use crate::features::laporan::use_cases::{EksporLaporanDaerah, PermintaanDaerah};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::wilayah::domain::KodeWilayah;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::laporan_pusat::unduhan;
use crate::http::handlers::periode_laporan::{IsianPeriode, PESAN_PERIODE, baca_periode};
use crate::http::konteks::konteks_oleh;

/// Kode kab/kota dipisah koma, misalnya `kabkota=3507,3573`.
#[laravel::query]
pub struct IsianKabkota {
    kabkota: Option<String>,
}

pub async fn ekspor(
    pengguna: Authenticated<Pengguna>,
    Query(isian): Query<IsianKabkota>,
    Query(periode): Query<IsianPeriode>,
) -> laravel::Result<Response> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let (Some(kabkota), Ok(periode)) = (kode_kabkota(&isian), baca_periode(&periode)) else {
        return kembali(PESAN_PERIODE);
    };
    let filter = match FilterDaerah::baru(kabkota, &cakupan) {
        Ok(filter) => filter,
        Err(galat) => return galat_filter(galat),
    };
    let ekspor = ekspor_oleh(&pengguna);
    let permintaan = PermintaanDaerah {
        filter: &filter,
        periode,
        cakupan: &cakupan,
    };
    let buku = db::transaction(async |_| Ok(ekspor.jalankan(&permintaan).await?)).await?;
    unduhan(&buku)
}

type EksporDaerahDatabase =
    EksporLaporanDaerah<RepositoriLaporanDaerahDatabase, RepositoriLogDatabase>;

fn ekspor_oleh(pengguna: &Pengguna) -> EksporDaerahDatabase {
    let konteks = konteks_oleh(pengguna);
    EksporLaporanDaerah::new(
        RepositoriLaporanDaerahDatabase,
        RepositoriLogDatabase,
        konteks,
    )
}

/// `None` bila ada kode yang bukan kode wilayah.
fn kode_kabkota(isian: &IsianKabkota) -> Option<Vec<KodeWilayah>> {
    let teks = isian.kabkota.as_deref().unwrap_or_default();
    let potongan = teks
        .split(',')
        .map(str::trim)
        .filter(|kode| !kode.is_empty());
    potongan.map(|kode| KodeWilayah::dari(kode).ok()).collect()
}

fn galat_filter(galat: FilterDaerahTidakSah) -> laravel::Result<Response> {
    match galat {
        FilterDaerahTidakSah::DiLuarCakupan => Err(laravel::abort(404)),
        FilterDaerahTidakSah::KabkotaKosong | FilterDaerahTidakSah::BukanKabkota => {
            kembali("Pilih minimal satu kab/kota.")
        }
    }
}

fn kembali(pesan: &'static str) -> laravel::Result<Response> {
    Ok(Redirect::back().with("galat", pesan).into_response())
}
