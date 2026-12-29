//! D-100: Admin mengubah data santri (hak koreksi UU PDP). Hanya di grup Admin; santri yang tidak
//! ada 404. Foto lama dihapus setelah transaksi berhasil.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::santri::domain::{
    DataSantriDiubah, JenisKelamin, PenyimpanFoto, ProfilSantri,
};
use crate::features::santri::infrastructure::{PenyimpanFotoDisk, RepositoriUbahSantriDatabase};
use crate::features::santri::use_cases::{
    GagalUbahSantri, IsianUbahSantri, PortUbahSantri, UbahDataSantri,
};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;
use crate::http::handlers::domisili_santri::profil_atau_404;
use crate::http::handlers::pendaftaran_santri::isian_tidak_sah;
use crate::http::konteks::konteks_oleh;
use crate::waktu::ke_tanggal;

#[laravel::input]
#[validate(anyone)]
pub struct FormulirUbahSantri {
    #[validate(required.message("Nama wajib diisi."))]
    nama: String,
    #[validate(
        required.message("Pilih jenis kelamin."),
        one_of("L", "P").message("Pilih jenis kelamin.")
    )]
    jenis_kelamin: String,
    #[validate(required.message("Tempat lahir wajib diisi."))]
    tempat_lahir: String,
    #[validate(
        required.message("Tanggal lahir wajib diisi."),
        date.message("Tanggal harus DD-MM-YYYY.")
    )]
    tanggal_lahir: Date,
    #[validate(required.message("No. HP wajib diisi."))]
    no_hp: String,
    email: Option<String>,
    pekerjaan: Option<String>,
    #[validate(
        mimes("jpg", "png").message("Foto harus JPG atau PNG."),
        max_kilobytes(1024).message("Foto maksimal 1 MB.")
    )]
    foto: Option<UploadedFile>,
}

pub async fn edit(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let profil = profil_atau_404(&id.to_string(), &cakupan).await?;
    Ok(inertia::render(
        "santri/Ubah",
        props! { "santri" => props_ubah(&profil) },
    ))
}

/// Isian saat ini untuk formulir; NIK tidak diubah di sini (NIK-03).
fn props_ubah(profil: &ProfilSantri) -> Value {
    let (santri, data) = (&profil.santri, &profil.data_diri);
    json!({
        "id": santri.id,
        "nama": santri.nama,
        "jenisKelamin": santri.jenis_kelamin.kode(),
        "tempatLahir": profil.tempat_lahir,
        "tanggalLahir": santri.tanggal_lahir.map(iso),
        "noHp": data.no_hp,
        "email": data.email,
        "pekerjaan": data.pekerjaan,
        "adaFoto": profil.is_ada_foto,
    })
}

pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirUbahSantri>,
) -> laravel::Result<Redirect> {
    let isian = IsianUbahSantri {
        santri_id: id.to_string(),
        data: data_diubah(form).await?,
    };
    let konteks = konteks_oleh(&pengguna);
    let ubah = ubah_data();
    let hasil = db::transaction(async |_| Ok(ubah.jalankan(&isian, &konteks).await?)).await;
    let hasil = hasil.map_err(galat_ubah)?;
    if let Some(lama) = hasil.foto_lama {
        // File yatim tidak merusak data; galat hapus tidak membatalkan ubahan yang tersimpan.
        PenyimpanFotoDisk.hapus(&lama).await.ok();
    }
    let profil = format!("/santri/{}", isian.santri_id);
    Ok(Redirect::to(profil).with("status", "Data santri tersimpan."))
}

type UbahDataSantriDatabase =
    UbahDataSantri<RepositoriUbahSantriDatabase, PenyimpanFotoDisk, RepositoriLogDatabase>;

fn ubah_data() -> UbahDataSantriDatabase {
    UbahDataSantri::new(PortUbahSantri {
        santri: RepositoriUbahSantriDatabase,
        foto: PenyimpanFotoDisk,
        log: RepositoriLogDatabase,
    })
}

async fn data_diubah(form: FormulirUbahSantri) -> laravel::Result<DataSantriDiubah> {
    let Some(jenis_kelamin) = JenisKelamin::dari_kode(&form.jenis_kelamin) else {
        invalid!(jenis_kelamin => "Pilih jenis kelamin.");
    };
    let Ok(tanggal_lahir) = ke_tanggal(form.tanggal_lahir) else {
        invalid!(tanggal_lahir => "Tanggal harus DD-MM-YYYY.");
    };
    let foto = isi_foto(form.foto).await?;
    Ok(DataSantriDiubah {
        nama: form.nama,
        jenis_kelamin,
        tempat_lahir: form.tempat_lahir,
        tanggal_lahir,
        pekerjaan: form.pekerjaan,
        no_hp: form.no_hp,
        email: form.email,
        foto,
    })
}

async fn isi_foto(foto: Option<UploadedFile>) -> laravel::Result<Option<Vec<u8>>> {
    match foto {
        Some(foto) => Ok(Some(foto.bytes().await?.to_vec())),
        None => Ok(None),
    }
}

/// Galat isian kembali ke formulir per isian; santri yang tidak ada 404; galat lain 500.
fn galat_ubah(galat: laravel::Error) -> laravel::Error {
    match galat.downcast_ref::<GagalUbahSantri>() {
        Some(GagalUbahSantri::Isian(bidang)) => isian_tidak_sah(bidang).into(),
        Some(GagalUbahSantri::SantriTidakDitemukan) => laravel::abort(404),
        Some(GagalUbahSantri::Penyimpanan(_)) | None => galat,
    }
}
