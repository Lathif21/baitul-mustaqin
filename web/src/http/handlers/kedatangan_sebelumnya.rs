//! SAN-06, D-63: Admin mengisi atau mengoreksi jumlah kedatangan sebelumnya kapan saja. Rute ini
//! di grup pusat (Admin saja, AUTH-04).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::bersama::Tanggal;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::santri::infrastructure::RepositoriKedatanganSebelumnyaDatabase;
use crate::features::santri::use_cases::{
    GagalUbahKedatangan, IsianKedatangan, UbahKedatanganSebelumnya,
};
use crate::http::handlers::domisili_santri::{profil_atau_404, props_santri};
use crate::http::konteks::konteks_oleh;
use crate::waktu::sekarang;

const PESAN_JUMLAH: &str = "Isi dengan angka 0 atau lebih, atau kosongkan bila belum diketahui.";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirKedatangan {
    jumlah: Option<String>,
}

/// Batas wajar OP-09 dikirim ke halaman, yang memperingatkan tanpa menolak (D-63).
pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let profil = profil_atau_404(&id.to_string(), &CakupanWilayah::Semua).await?;
    let kedatangan = profil.kedatangan;
    Ok(inertia::render(
        "santri/KedatanganSebelumnya",
        props! {
            "santri" => props_santri(&profil),
            "jumlah" => kedatangan.sebelumnya,
            "perluCek" => kedatangan.is_perlu_cek,
            "batasWajar" => kedatangan.batas_wajar(Tanggal::wib_pada(sekarang())),
        },
    ))
}

/// Disimpan bersama lognya dalam satu transaksi, lalu kembali ke profil dengan status baru.
pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirKedatangan>,
) -> laravel::Result<Redirect> {
    let isian = IsianKedatangan {
        santri_id: id.to_string(),
        jumlah: jumlah_dari(form.jumlah)?,
    };
    let konteks = konteks_oleh(&pengguna);
    let ubah = UbahKedatanganSebelumnya::new(
        RepositoriKedatanganSebelumnyaDatabase,
        RepositoriLogDatabase,
    );
    let hasil = db::transaction(async |_| Ok(ubah.jalankan(&isian, &konteks).await?)).await;
    hasil.map_err(galat_kedatangan)?;
    let pesan = "Jumlah kedatangan sebelumnya tersimpan.";
    Ok(Redirect::to(format!("/santri/{}", isian.santri_id)).with("status", pesan))
}

/// Kosong berarti "belum diisi"; selain itu harus bilangan bulat 0 atau lebih.
fn jumlah_dari(isian: Option<String>) -> laravel::Result<Option<u32>> {
    let isian = isian.unwrap_or_default();
    let isian = isian.trim();
    if isian.is_empty() {
        return Ok(None);
    }
    let Ok(jumlah) = isian.parse::<u32>() else {
        invalid!(jumlah => PESAN_JUMLAH);
    };
    if i32::try_from(jumlah).is_err() {
        invalid!(jumlah => PESAN_JUMLAH);
    }
    Ok(Some(jumlah))
}

fn galat_kedatangan(galat: laravel::Error) -> laravel::Error {
    match galat.downcast_ref::<GagalUbahKedatangan>() {
        Some(GagalUbahKedatangan::SantriTidakDitemukan) => laravel::abort(404),
        Some(GagalUbahKedatangan::Penyimpanan(_)) | None => galat,
    }
}
