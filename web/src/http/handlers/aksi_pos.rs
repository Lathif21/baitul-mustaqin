//! OFF-02, D-83: aksi pos yang ditolak. Admin dan DPD melihat daftarnya dalam cakupan (DPD: aksi
//! santri wilayahnya); hanya Admin yang menandainya sudah ditinjau dengan catatan wajib. Isi
//! mentah aksi tidak dikirim ke halaman (PRIV-01). Query string hanya berisi status dan halaman.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::sinkron::domain::{
    AksiDitolak, CatatanTidakSah, FilterAksiPos, SantriAksi, StatusTinjauan, Tinjauan,
};
use crate::features::sinkron::infrastructure::RepositoriTinjauanDatabase;
use crate::features::sinkron::use_cases::{DaftarAksiPos, GagalTinjauAksi, TinjauAksi};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::pesan_penolakan::pesan_penolakan;
use crate::http::konteks::konteks_oleh;
use crate::waktu::ke_timestamp;

/// Status selain `ditinjau` berarti tab "Perlu ditinjau".
#[laravel::query]
pub struct FilterHalamanAksiPos {
    status: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    halaman: u32,
}

#[laravel::input]
#[validate(anyone)]
pub struct FormulirTinjauan {
    #[validate(
        required.message("Catatan tinjauan wajib diisi."),
        max_length(500).message("Catatan tinjauan paling panjang 500 karakter.")
    )]
    catatan: String,
}

pub async fn index(
    pengguna: Authenticated<Pengguna>,
    Query(filter): Query<FilterHalamanAksiPos>,
) -> laravel::Result<Page> {
    let (cakupan, filter) = (cakupan_untuk(&pengguna).await?, filter_dari(&filter));
    let halaman = DaftarAksiPos::new(RepositoriTinjauanDatabase)
        .jalankan(&filter, &cakupan)
        .await?;
    let aksi = halaman.aksi.iter().map(props_aksi);
    Ok(inertia::render(
        "aksi-pos/Daftar",
        props! {
            "aksi" => aksi.collect::<laravel::Result<Vec<_>>>()?,
            "tab" => filter.status.kode(),
            "halaman" => filter.halaman,
            "adaBerikutnya" => halaman.ada_berikutnya,
            "bolehMeninjau" => pengguna.is_admin(),
        },
    ))
}

fn filter_dari(filter: &FilterHalamanAksiPos) -> FilterAksiPos {
    let status = match filter.status.as_deref() {
        Some("ditinjau") => StatusTinjauan::SudahDitinjau,
        _ => StatusTinjauan::PerluDitinjau,
    };
    FilterAksiPos {
        status,
        halaman: filter.halaman,
    }
}

/// Formulir tinjauan; aksi yang tidak ditolak atau tidak ada menjadi 404.
pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let aksi = DaftarAksiPos::new(RepositoriTinjauanDatabase)
        .temukan(&id.to_string(), &CakupanWilayah::Semua)
        .await?;
    let aksi = aksi.ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "aksi-pos/Tinjau",
        props! { "aksi" => props_aksi(&aksi)? },
    ))
}

pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirTinjauan>,
) -> laravel::Result<Redirect> {
    let (aksi_id, konteks) = (id.to_string(), konteks_oleh(&pengguna));
    let tinjau = TinjauAksi::new(RepositoriTinjauanDatabase, RepositoriLogDatabase, konteks);
    let hasil = db::transaction(async |_| Ok(tinjau.jalankan(&aksi_id, &form.catatan).await));
    match hasil.await? {
        Ok(()) => Ok(Redirect::to("/aksi-pos").with("status", "Aksi ditandai sudah ditinjau.")),
        Err(galat) => galat_tinjau(galat),
    }
}

fn galat_tinjau(galat: GagalTinjauAksi) -> laravel::Result<Redirect> {
    match galat {
        GagalTinjauAksi::AksiTidakDitemukan => Err(laravel::abort(404)),
        GagalTinjauAksi::SudahDitinjau => {
            let pesan = "Aksi ini sudah ditinjau.";
            Ok(Redirect::to("/aksi-pos").with("galat", pesan))
        }
        GagalTinjauAksi::Catatan(CatatanTidakSah::Kosong) => {
            invalid!(catatan => "Catatan tinjauan wajib diisi.")
        }
        GagalTinjauAksi::Catatan(CatatanTidakSah::TerlaluPanjang) => {
            invalid!(catatan => "Catatan tinjauan paling panjang 500 karakter.")
        }
        GagalTinjauAksi::Penyimpanan(_) => Err(galat.into()),
    }
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_aksi(aksi: &AksiDitolak) -> laravel::Result<Value> {
    Ok(json!({
        "id": aksi.id,
        "jenis": aksi.jenis,
        "terjadiAt": ke_timestamp(aksi.terjadi_at)?.to_string(),
        "perangkat": aksi.perangkat,
        "adminPos": aksi.admin_pos,
        "alasan": pesan_penolakan(aksi.penolakan),
        "santri": aksi.santri.as_ref().map(props_santri),
        "tinjauan": aksi.tinjauan.as_ref().map(props_tinjauan).transpose()?,
    }))
}

fn props_santri(santri: &SantriAksi) -> Value {
    json!({ "id": santri.id, "nomor": santri.nomor, "nama": santri.nama })
}

fn props_tinjauan(tinjauan: &Tinjauan) -> laravel::Result<Value> {
    Ok(json!({
        "oleh": tinjauan.oleh,
        "waktu": ke_timestamp(tinjauan.waktu)?.to_string(),
        "catatan": tinjauan.catatan,
    }))
}
