//! IMP-04 s.d. IMP-06: Admin menekan "Simpan ke data santri"; job antrean membuat santri dari
//! baris terbaca (D-70). URL hanya berisi ID batch.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::impor::infrastructure::{AntreanImporDatabase, RepositoriImporDatabase};
use crate::features::impor::use_cases::{GagalSimpanImpor, MulaiSimpanImpor, PortMulaiSimpan};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::konteks::konteks_oleh;

/// Tanda mulai, job, dan log tercatat dalam satu transaksi; hanya galat penyimpanan yang
/// membatalkannya, karena galat aturan terjadi sebelum ada yang ditulis.
pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (id, konteks) = (id.to_string(), konteks_oleh(&pengguna));
    let mulai = MulaiSimpanImpor::new(PortMulaiSimpan {
        laporan: RepositoriImporDatabase,
        simpan: RepositoriImporDatabase,
        antrean: AntreanImporDatabase,
        log: RepositoriLogDatabase,
    });
    let hasil = db::transaction(async |_| match mulai.jalankan(&id, &konteks).await {
        Err(galat @ GagalSimpanImpor::Penyimpanan(_)) => Err(galat.into()),
        hasil => Ok(hasil),
    })
    .await?;
    let kembali = Redirect::to(format!("/impor/{id}"));
    match hasil {
        Ok(()) => Ok(kembali.with("status", "Penyimpanan ke data santri dimulai.")),
        Err(galat) => tanggapi_galat(kembali, galat),
    }
}

fn tanggapi_galat(kembali: Redirect, galat: GagalSimpanImpor) -> laravel::Result<Redirect> {
    match pesan(&galat) {
        Some(pesan) => Ok(kembali.with("galat", pesan)),
        None if matches!(galat, GagalSimpanImpor::TidakDitemukan) => Err(laravel::abort(404)),
        None => Err(galat.into()),
    }
}

fn pesan(galat: &GagalSimpanImpor) -> Option<&'static str> {
    match galat {
        GagalSimpanImpor::BelumSiap => Some("Batch ini belum bisa disimpan ke data santri."),
        GagalSimpanImpor::KabkotaBelumCocok => Some("Cocokkan dulu semua kab/kota batch ini."),
        GagalSimpanImpor::SudahDisimpan => Some("Batch ini sudah disimpan ke data santri."),
        GagalSimpanImpor::TidakDitemukan
        | GagalSimpanImpor::Nomor(_)
        | GagalSimpanImpor::Santri(_)
        | GagalSimpanImpor::Penyimpanan(_) => None,
    }
}
