use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::bersama::Tanggal;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{DataSantriBaru, IsianDomisili, JenisKelamin};
use crate::features::santri::use_cases::Pendaftar;
use crate::features::wilayah::domain::{KodeWilayah, Wilayah};
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::features::wilayah::use_cases::{DaftarPilihan, PilihanWilayah, Terpilih};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::pendaftaran_santri::{
    KUNCI_PEMILIK_NIK, daftarkan, galat_pendaftaran, pesan_tersimpan,
};
use crate::http::konteks::konteks_oleh;
use crate::waktu::ke_tanggal;

const PESAN_DESA: &str = "Pilih desa/kelurahan domisili.";

/// Wilayah yang sudah dipilih, untuk memuat pilihan tingkat berikutnya (kode wilayah saja).
#[laravel::query]
pub struct PilihanDomisili {
    provinsi: Option<String>,
    kabkota: Option<String>,
    kecamatan: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct FormulirSantri {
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
    #[validate(required.message("NIK wajib diisi."))]
    nik: String,
    #[validate(required.message("No. HP wajib diisi."))]
    no_hp: String,
    email: Option<String>,
    pekerjaan: Option<String>,
    #[validate(max_value(999).message("Jumlah kedatangan harus angka 0–999."))]
    jumlah_kedatangan_sebelumnya: Option<u32>,
    #[validate(required.message("Pilih desa/kelurahan domisili."))]
    kode_desa: String,
    alamat_detail: Option<String>,
    rt: Option<String>,
    rw: Option<String>,
    #[serde(default)]
    persetujuan: bool,
    #[validate(
        required.message("Foto wajib diisi."),
        mimes("jpg", "png").message("Foto harus JPG atau PNG."),
        max_kilobytes(1024).message("Foto maksimal 1 MB.")
    )]
    foto: UploadedFile,
}

/// SAN-01: formulir santri baru. Pilihan domisili dimuat ulang per tingkat (partial reload).
pub async fn create(
    pengguna: Authenticated<Pengguna>,
    session: Session,
    Query(pilihan): Query<PilihanDomisili>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let daftar = PilihanWilayah::new(RepositoriWilayahDatabase)
        .jalankan(&terpilih(&pilihan), &cakupan)
        .await?;
    Ok(inertia::render(
        "santri/Baru",
        props! {
            "wilayah" => props_wilayah(&daftar),
            "wilayahTetap" => cakupan.kode_kabkota().is_some(),
            "pemilikNik" => session.get::<String>(KUNCI_PEMILIK_NIK),
        },
    ))
}

/// Santri, domisili, nomor, dan entri log tersimpan dalam satu transaksi; formulir tetap terbuka
/// untuk santri berikutnya.
pub async fn store(
    pengguna: Authenticated<Pengguna>,
    session: Session,
    Valid(form): Valid<FormulirSantri>,
) -> laravel::Result<Redirect> {
    let data = data_santri(form).await?;
    let (cakupan, konteks) = (cakupan_untuk(&pengguna).await?, konteks_oleh(&pengguna));
    let pendaftar = Pendaftar {
        konteks: &konteks,
        cakupan: &cakupan,
    };
    let daftarkan = daftarkan();
    let hasil = db::transaction(async |_| Ok(daftarkan.jalankan(&data, &pendaftar).await?)).await;
    let hasil = hasil.map_err(|galat| galat_pendaftaran(galat, &session))?;
    Ok(Redirect::to("/santri/baru").with("status", pesan_tersimpan(&hasil)))
}

fn terpilih(pilihan: &PilihanDomisili) -> Terpilih {
    let kode = |nilai: &Option<String>| nilai.as_deref().and_then(|v| KodeWilayah::dari(v).ok());
    Terpilih {
        provinsi: kode(&pilihan.provinsi),
        kabkota: kode(&pilihan.kabkota),
        kecamatan: kode(&pilihan.kecamatan),
    }
}

pub fn props_wilayah(daftar: &DaftarPilihan) -> Value {
    let pilihan = |wilayah: &[Wilayah]| -> Vec<Value> {
        let satu = |w: &Wilayah| json!({ "kode": w.kode.nilai(), "nama": w.nama });
        wilayah.iter().map(satu).collect()
    };
    let kode = |kode: &Option<KodeWilayah>| kode.as_ref().map(|k| k.nilai().to_owned());
    let terpilih = &daftar.terpilih;
    json!({
        "provinsi": pilihan(&daftar.provinsi),
        "kabkota": pilihan(&daftar.kabkota),
        "kecamatan": pilihan(&daftar.kecamatan),
        "desa": pilihan(&daftar.desa),
        "terpilih": {
            "provinsi": kode(&terpilih.provinsi),
            "kabkota": kode(&terpilih.kabkota),
            "kecamatan": kode(&terpilih.kecamatan),
        },
    })
}

async fn data_santri(form: FormulirSantri) -> laravel::Result<DataSantriBaru> {
    let domisili = isian_domisili(&form)?;
    let Some(jenis_kelamin) = JenisKelamin::dari_kode(&form.jenis_kelamin) else {
        invalid!(jenis_kelamin => "Pilih jenis kelamin.");
    };
    Ok(DataSantriBaru {
        tanggal_lahir: tanggal(form.tanggal_lahir)?,
        foto: form.foto.bytes().await?.to_vec(),
        domisili,
        nama: form.nama,
        jenis_kelamin,
        tempat_lahir: form.tempat_lahir,
        nik: form.nik,
        no_hp: form.no_hp,
        email: form.email,
        pekerjaan: form.pekerjaan,
        jumlah_kedatangan_sebelumnya: form.jumlah_kedatangan_sebelumnya,
        persetujuan: form.persetujuan,
    })
}

fn isian_domisili(form: &FormulirSantri) -> laravel::Result<IsianDomisili> {
    let Ok(kode_desa) = KodeWilayah::dari(&form.kode_desa) else {
        invalid!(kode_desa => PESAN_DESA);
    };
    Ok(IsianDomisili {
        kode_desa,
        alamat_detail: form.alamat_detail.clone(),
        rt: form.rt.clone(),
        rw: form.rw.clone(),
    })
}

fn tanggal(tanggal: Date) -> laravel::Result<Tanggal> {
    let Ok(tanggal) = ke_tanggal(tanggal) else {
        invalid!(tanggal_lahir => "Tanggal harus DD-MM-YYYY.");
    };
    Ok(tanggal)
}
