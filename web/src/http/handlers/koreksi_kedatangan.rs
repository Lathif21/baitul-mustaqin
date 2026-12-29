//! KED-04, D-85: Admin mengoreksi waktu masuk dan keluar kedatangan dengan alasan wajib. Waktu
//! diisi dalam WIB presisi menit; koreksi lama tampil di halaman yang sama.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::kedatangan::domain::{
    AlasanTidakSah, GagalKoreksi, KedatanganUntukKoreksi, KoreksiTercatat, WaktuKedatangan,
};
use crate::features::kedatangan::infrastructure::RepositoriKoreksiKedatanganDatabase;
use crate::features::kedatangan::use_cases::{
    GagalKoreksiKedatangan, IsianKoreksi, KoreksiKedatangan, LihatKoreksiKedatangan,
};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::konteks::konteks_oleh;
use crate::waktu::{dari_menit_wib, ke_timestamp};

const FORMAT_WAKTU: &str = "Isi tanggal dan jam dengan benar.";
const MASIH_DI_PONDOK: &str = "Santri masih di pondok; waktu keluar dicatat lewat scan keluar.";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirKoreksi {
    #[validate(required.message("Waktu masuk wajib diisi."))]
    waktu_masuk: String,
    waktu_keluar: Option<String>,
    #[validate(
        required.message("Alasan koreksi wajib diisi."),
        max_length(500).message("Alasan koreksi paling panjang 500 karakter.")
    )]
    alasan: String,
}

pub async fn edit(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let lihat = LihatKoreksiKedatangan::new(RepositoriKoreksiKedatanganDatabase);
    let ditemukan = lihat.jalankan(&id.to_string()).await?;
    let (kedatangan, koreksi) = ditemukan.ok_or_else(|| laravel::abort(404))?;
    let koreksi = koreksi.iter().map(props_koreksi);
    Ok(inertia::render(
        "kedatangan/Koreksi",
        props! {
            "kedatangan" => props_kedatangan(&kedatangan)?,
            "koreksi" => koreksi.collect::<laravel::Result<Vec<_>>>()?,
        },
    ))
}

pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirKoreksi>,
) -> laravel::Result<Redirect> {
    let isian = isian_dari(id.to_string(), form)?;
    let repositori = RepositoriKoreksiKedatanganDatabase;
    let koreksi =
        KoreksiKedatangan::new(repositori, RepositoriLogDatabase, konteks_oleh(&pengguna));
    let hasil = db::transaction(async |_| Ok(koreksi.jalankan(&isian).await));
    match hasil.await? {
        Ok(santri_id) => {
            let profil = format!("/santri/{santri_id}");
            Ok(Redirect::to(profil).with("status", "Kedatangan dikoreksi."))
        }
        Err(galat) => galat_koreksi(galat),
    }
}

fn isian_dari(kedatangan_id: String, form: FormulirKoreksi) -> laravel::Result<IsianKoreksi> {
    let Some(masuk) = dari_menit_wib(&form.waktu_masuk) else {
        invalid!(waktu_masuk => FORMAT_WAKTU);
    };
    let keluar = form.waktu_keluar.filter(|teks| !teks.trim().is_empty());
    let keluar = keluar.map(|teks| dari_menit_wib(&teks));
    if keluar.is_some_and(|waktu| waktu.is_none()) {
        invalid!(waktu_keluar => FORMAT_WAKTU);
    }
    let waktu = WaktuKedatangan {
        masuk,
        keluar: keluar.flatten(),
    };
    let alasan = form.alasan;
    Ok(IsianKoreksi {
        kedatangan_id,
        waktu,
        alasan,
    })
}

fn galat_koreksi(galat: GagalKoreksiKedatangan) -> laravel::Result<Redirect> {
    match galat {
        GagalKoreksiKedatangan::TidakDitemukan => Err(laravel::abort(404)),
        GagalKoreksiKedatangan::Waktu(galat) => galat_waktu(galat),
        GagalKoreksiKedatangan::Alasan(AlasanTidakSah::Kosong) => {
            invalid!(alasan => "Alasan koreksi wajib diisi.")
        }
        GagalKoreksiKedatangan::Alasan(AlasanTidakSah::TerlaluPanjang) => {
            invalid!(alasan => "Alasan koreksi paling panjang 500 karakter.")
        }
        GagalKoreksiKedatangan::TumpangTindih => {
            invalid!(waktu_masuk => "Waktu ini beririsan dengan kedatangan lain santri ini.")
        }
        GagalKoreksiKedatangan::Penyimpanan(_) => Err(galat.into()),
    }
}

fn galat_waktu(galat: GagalKoreksi) -> laravel::Result<Redirect> {
    match galat {
        GagalKoreksi::KeluarSebelumMasuk => {
            invalid!(waktu_keluar => "Waktu keluar harus setelah waktu masuk.")
        }
        GagalKoreksi::DiMasaDepan => invalid!(waktu_masuk => "Waktu tidak boleh di masa depan."),
        GagalKoreksi::KedatanganAktif => {
            invalid!(waktu_keluar => MASIH_DI_PONDOK)
        }
        GagalKoreksi::KeluarWajib => invalid!(waktu_keluar => "Waktu keluar wajib diisi."),
        GagalKoreksi::TidakAdaPerubahan => {
            invalid!(waktu_masuk => "Tidak ada waktu yang berubah.")
        }
    }
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_kedatangan(kedatangan: &KedatanganUntukKoreksi) -> laravel::Result<Value> {
    let keluar = kedatangan.waktu_keluar.map(ke_timestamp).transpose()?;
    Ok(json!({
        "id": kedatangan.id,
        "santri": {
            "id": kedatangan.santri_id,
            "nama": kedatangan.nama_santri,
            "nomor": kedatangan.nomor_santri,
        },
        "waktuMasuk": ke_timestamp(kedatangan.waktu_masuk)?.to_string(),
        "waktuKeluar": keluar.map(|waktu| waktu.to_string()),
    }))
}

fn props_koreksi(koreksi: &KoreksiTercatat) -> laravel::Result<Value> {
    Ok(json!({
        "kolom": koreksi.kolom.kode(),
        "nilaiLama": ke_timestamp(koreksi.nilai_lama)?.to_string(),
        "nilaiBaru": ke_timestamp(koreksi.nilai_baru)?.to_string(),
        "alasan": koreksi.alasan,
        "oleh": koreksi.oleh,
        "waktu": ke_timestamp(koreksi.waktu)?.to_string(),
    }))
}
