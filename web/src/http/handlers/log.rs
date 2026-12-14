use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::features::log::domain::{Aksi, BarisLog, FilterLog};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::log::use_cases::LihatLog;
use crate::http::handlers::kelola_akun::kelola;
use crate::waktu::{awal_hari_wib, ke_timestamp};

/// Filter dari URL; nilai yang tidak valid diabaikan. Tanggal dalam WIB, `sampai` ikut dihitung.
#[laravel::query]
pub struct FilterHalamanLog {
    pengguna: Option<Uuid>,
    aksi: Option<String>,
    dari: Option<Date>,
    sampai: Option<Date>,
    #[default = 1]
    #[validate(min_value(1))]
    halaman: u32,
}

/// LOG-04: Admin melihat log, terbaru dulu, 50 entri per halaman, tanpa ubah atau hapus.
pub async fn index(Query(filter): Query<FilterHalamanLog>) -> laravel::Result<Page> {
    let halaman = LihatLog::new(RepositoriLogDatabase)
        .jalankan(&filter_log(&filter)?, filter.halaman)
        .await?;
    let baris = halaman
        .baris
        .iter()
        .map(baris_log)
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(inertia::render(
        "log/Daftar",
        props! {
            "baris" => baris,
            "adaBerikutnya" => halaman.ada_berikutnya,
            "filter" => isian_filter(&filter),
            "akun" => pilihan_akun().await?,
            "kodeAksi" => Aksi::SEMUA.map(Aksi::kode).to_vec(),
        },
    ))
}

fn filter_log(filter: &FilterHalamanLog) -> laravel::Result<FilterLog> {
    let hari_sesudah = |tanggal: Date| tanggal.tomorrow();
    Ok(FilterLog {
        pengguna_id: filter.pengguna.map(|id| id.to_string()),
        aksi: filter.aksi.as_deref().and_then(Aksi::dari_kode),
        mulai: filter.dari.map(awal_hari_wib).transpose()?,
        sebelum: filter
            .sampai
            .map(hari_sesudah)
            .transpose()?
            .map(awal_hari_wib)
            .transpose()?,
    })
}

fn isian_filter(filter: &FilterHalamanLog) -> Value {
    json!({
        "pengguna": filter.pengguna.map(|id| id.to_string()),
        "aksi": filter.aksi.as_deref().and_then(Aksi::dari_kode).map(Aksi::kode),
        "dari": filter.dari.map(|tanggal| tanggal.to_string()),
        "sampai": filter.sampai.map(|tanggal| tanggal.to_string()),
        "halaman": filter.halaman,
    })
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn baris_log(baris: &BarisLog) -> laravel::Result<Value> {
    Ok(json!({
        "waktu": ke_timestamp(baris.waktu)?.to_string(),
        "pelaku": baris.username_pelaku,
        "aksi": baris.aksi,
        "entitas": baris.entitas,
        "usernameEntitas": baris.username_entitas,
        "alasan": baris.alasan,
        "sumber": baris.sumber,
    }))
}

/// Hanya ID dan username: cukup untuk memilih akun di filter.
async fn pilihan_akun() -> laravel::Result<Vec<Value>> {
    let akun = kelola().daftar().await?;
    Ok(akun
        .iter()
        .map(|satu| json!({ "id": satu.id, "username": satu.username }))
        .collect())
}
