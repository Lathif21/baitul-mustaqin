use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::features::akun::domain::{PasswordBaru, Username};
use crate::features::akun::infrastructure::{Pengguna, RepositoriPenggunaDatabase};
use crate::features::akun::use_cases::{BuatAkun, DataAkunBaru, GagalBuatAkun, JenisAkun};
use crate::features::dpd::infrastructure::RepositoriDpdDatabase;
use crate::features::dpd::use_cases::{BuatDpd, GagalBuatDpd};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::wilayah::domain::KodeWilayah;
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::features::wilayah::use_cases::DaftarKabkota;
use crate::http::konteks::konteks_oleh;

const PESAN_USERNAME: &str = "Username harus 3–32 huruf kecil, angka, titik, _ atau -.";
const PESAN_KABKOTA: &str = "Pilih kab/kota untuk akun DPD.";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirAkun {
    #[validate(required.message("Username wajib diisi."))]
    username: String,
    #[validate(required.message("Nama tampilan wajib diisi."))]
    nama_tampilan: String,
    #[validate(
        required.message("Pilih jenis akun."),
        one_of("admin", "dpd").message("Pilih jenis akun.")
    )]
    role: String,
    #[serde(default)]
    kode_kabkota: Option<String>,
    #[validate(
        required.message("Password wajib diisi."),
        confirmed.message("Konfirmasi password tidak sama.")
    )]
    password: Password,
}

/// AUTH-02: formulir akun baru; akun DPD memilih kab/kota (D-54).
pub async fn create() -> laravel::Result<Page> {
    let kabkota = DaftarKabkota::new(RepositoriWilayahDatabase)
        .jalankan()
        .await?;
    let pilihan: Vec<_> = kabkota
        .iter()
        .map(|satu| {
            let kode = satu.kode.nilai();
            json!({ "kode": kode, "nama": satu.nama, "provinsi": satu.nama_provinsi })
        })
        .collect();
    Ok(inertia::render(
        "akun/Buat",
        props! { "kabkota" => pilihan },
    ))
}

/// Akun baru dan entri log-nya tersimpan dalam satu transaksi (LOG-01).
pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Valid(form): Valid<FormulirAkun>,
) -> laravel::Result<Redirect> {
    let data = data_akun(&form)?;
    let dpd = BuatDpd::new(RepositoriWilayahDatabase, RepositoriDpdDatabase);
    let buat = BuatAkun::new(RepositoriPenggunaDatabase, dpd, RepositoriLogDatabase);
    let konteks = konteks_oleh(&pengguna);
    match db::transaction(async |_| Ok(buat.jalankan(&data, &konteks).await)).await? {
        Ok(_) => Ok(Redirect::to("/akun").with("status", "Akun dibuat.")),
        Err(GagalBuatAkun::UsernameSudahAda) => invalid!(username => "Username sudah dipakai."),
        Err(GagalBuatAkun::NamaTampilanKosong) => {
            invalid!(nama_tampilan => "Nama tampilan wajib diisi.")
        }
        Err(GagalBuatAkun::Dpd(GagalBuatDpd::Penyimpanan(galat))) => Err(galat.into()),
        Err(GagalBuatAkun::Dpd(_)) => invalid!(kode_kabkota => PESAN_KABKOTA),
        Err(galat @ GagalBuatAkun::Penyimpanan(_)) => Err(galat.into()),
    }
}

fn data_akun(form: &FormulirAkun) -> laravel::Result<DataAkunBaru> {
    let Ok(username) = Username::dari(&form.username) else {
        invalid!(username => PESAN_USERNAME);
    };
    Ok(DataAkunBaru {
        username,
        nama_tampilan: form.nama_tampilan.clone(),
        jenis: jenis_akun(form)?,
        password: password_baru(&form.password)?,
    })
}

fn jenis_akun(form: &FormulirAkun) -> laravel::Result<JenisAkun> {
    if form.role == "admin" {
        return Ok(JenisAkun::Admin);
    }
    let kode = form.kode_kabkota.as_deref().map(KodeWilayah::dari);
    let Some(Ok(kode_kabkota)) = kode else {
        invalid!(kode_kabkota => PESAN_KABKOTA);
    };
    Ok(JenisAkun::Dpd { kode_kabkota })
}

/// OP-08, D-54: password yang diketik Admin minimal 10 karakter.
pub fn password_baru(password: &Password) -> laravel::Result<PasswordBaru> {
    let Ok(password) = PasswordBaru::dari(password.as_str()) else {
        invalid!(password => "Password minimal 10 karakter.");
    };
    Ok(password)
}
