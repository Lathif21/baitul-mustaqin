//! TTP-04, D-85: Admin mencatat kejadian penitipan (hilang, rusak, tidak sesuai) dengan
//! keterangan wajib, untuk penitipan aktif maupun yang sudah diambil.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::penitipan::domain::{
    JenisKejadian, KejadianTercatat, KeteranganTidakSah, PenitipanUntukKejadian,
};
use crate::features::penitipan::infrastructure::RepositoriKejadianPenitipanDatabase;
use crate::features::penitipan::use_cases::{
    CatatKejadianPenitipan, GagalCatatKejadian, IsianKejadian, LihatKejadianPenitipan,
};
use crate::http::konteks::konteks_oleh;
use crate::waktu::ke_timestamp;

#[laravel::input]
#[validate(anyone)]
pub struct FormulirKejadian {
    #[validate(required.message("Pilih jenis kejadian."))]
    jenis: String,
    #[validate(
        required.message("Keterangan kejadian wajib diisi."),
        max_length(500).message("Keterangan kejadian paling panjang 500 karakter.")
    )]
    keterangan: String,
}

pub async fn index(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let lihat = LihatKejadianPenitipan::new(RepositoriKejadianPenitipanDatabase);
    let ditemukan = lihat.jalankan(&id.to_string()).await?;
    let (penitipan, kejadian) = ditemukan.ok_or_else(|| laravel::abort(404))?;
    let kejadian = kejadian.iter().map(props_kejadian);
    Ok(inertia::render(
        "penitipan/Kejadian",
        props! {
            "penitipan" => props_penitipan(&penitipan)?,
            "kejadian" => kejadian.collect::<laravel::Result<Vec<_>>>()?,
        },
    ))
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirKejadian>,
) -> laravel::Result<Redirect> {
    let isian = isian_dari(id.to_string(), form)?;
    let penitipan_id = isian.penitipan_id.clone();
    let repositori = RepositoriKejadianPenitipanDatabase;
    let catat =
        CatatKejadianPenitipan::new(repositori, RepositoriLogDatabase, konteks_oleh(&pengguna));
    let hasil = db::transaction(async |_| Ok(catat.jalankan(&isian).await));
    match hasil.await? {
        Ok(()) => {
            let halaman = format!("/penitipan/{penitipan_id}/kejadian");
            Ok(Redirect::to(halaman).with("status", "Kejadian penitipan dicatat."))
        }
        Err(galat) => galat_kejadian(galat),
    }
}

fn isian_dari(penitipan_id: String, form: FormulirKejadian) -> laravel::Result<IsianKejadian> {
    let Some(jenis) = JenisKejadian::dari_kode(&form.jenis) else {
        invalid!(jenis => "Pilih jenis kejadian.");
    };
    Ok(IsianKejadian {
        penitipan_id,
        jenis,
        keterangan: form.keterangan,
    })
}

fn galat_kejadian(galat: GagalCatatKejadian) -> laravel::Result<Redirect> {
    match galat {
        GagalCatatKejadian::TidakDitemukan => Err(laravel::abort(404)),
        GagalCatatKejadian::Keterangan(KeteranganTidakSah::Kosong) => {
            invalid!(keterangan => "Keterangan kejadian wajib diisi.")
        }
        GagalCatatKejadian::Keterangan(KeteranganTidakSah::TerlaluPanjang) => {
            invalid!(keterangan => "Keterangan kejadian paling panjang 500 karakter.")
        }
        GagalCatatKejadian::Penyimpanan(_) => Err(galat.into()),
    }
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_penitipan(penitipan: &PenitipanUntukKejadian) -> laravel::Result<Value> {
    let diambil = penitipan.diambil_at.map(ke_timestamp).transpose()?;
    Ok(json!({
        "id": penitipan.id,
        "santri": {
            "id": penitipan.santri_id,
            "nama": penitipan.nama_santri,
            "nomor": penitipan.nomor_santri,
        },
        "loker": penitipan.kode_loker,
        "dititipkanAt": ke_timestamp(penitipan.dititipkan_at)?.to_string(),
        "diambilAt": diambil.map(|waktu| waktu.to_string()),
    }))
}

fn props_kejadian(kejadian: &KejadianTercatat) -> laravel::Result<Value> {
    Ok(json!({
        "jenis": kejadian.jenis.kode(),
        "keterangan": kejadian.keterangan,
        "oleh": kejadian.oleh,
        "waktu": ke_timestamp(kejadian.waktu)?.to_string(),
    }))
}
