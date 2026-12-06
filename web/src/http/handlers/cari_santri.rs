use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::bersama::Tanggal;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{
    HasilCari, KataKunciSantri, KataKunciTidakSah, RingkasanSantri,
};
use crate::features::santri::infrastructure::RepositoriSantriDatabase;
use crate::features::santri::use_cases::CariSantri;
use crate::http::cakupan::cakupan_untuk;
use crate::waktu::ke_tanggal;

/// Kata kunci disimpan di sesi server, bukan di URL, karena berisi nama, nomor, atau NIK (D-61).
const KUNCI_SESI: &str = "pencarian_santri";

#[derive(Serialize, Deserialize)]
struct PencarianTersimpan {
    kata: String,
    tanggal_lahir: Option<Date>,
}

impl PencarianTersimpan {
    fn kata_kunci(&self) -> laravel::Result<Result<KataKunciSantri, KataKunciTidakSah>> {
        let tanggal_lahir = self.tanggal_lahir.map(ke_tanggal).transpose()?;
        Ok(KataKunciSantri::dari(&self.kata, tanggal_lahir))
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct FormulirCari {
    #[validate(required.message("Isi nomor santri, NIK, atau nama."))]
    kata: String,
    #[validate(date.message("Tanggal harus DD-MM-YYYY."))]
    tanggal_lahir: Option<Date>,
}

/// SAN-03: kata kunci diperiksa, disimpan di sesi, lalu kembali ke halaman hasil.
pub async fn store(
    session: Session,
    Valid(form): Valid<FormulirCari>,
) -> laravel::Result<Redirect> {
    let tersimpan = PencarianTersimpan {
        kata: form.kata,
        tanggal_lahir: form.tanggal_lahir,
    };
    tersimpan.kata_kunci()?.map_err(galat_kata_kunci)?;
    session.put(KUNCI_SESI, tersimpan);
    Ok(Redirect::to("/santri/cari"))
}

/// Pencarian dijalankan ulang dengan cakupan saat ini, jadi memuat ulang halaman tetap aman.
pub async fn index(pengguna: Authenticated<Pengguna>, session: Session) -> laravel::Result<Page> {
    let tersimpan: Option<PencarianTersimpan> = session.get(KUNCI_SESI);
    let hasil = match &tersimpan {
        Some(tersimpan) => cari(&pengguna, tersimpan).await?,
        None => None,
    };
    let isian = tersimpan.map(|t| json!({ "kata": t.kata, "tanggalLahir": t.tanggal_lahir }));
    Ok(inertia::render(
        "santri/Cari",
        props! { "isian" => isian, "hasil" => hasil.as_ref().map(props_hasil) },
    ))
}

async fn cari(
    pengguna: &Pengguna,
    tersimpan: &PencarianTersimpan,
) -> laravel::Result<Option<HasilCari>> {
    let Ok(kata) = tersimpan.kata_kunci()? else {
        return Ok(None);
    };
    let cakupan = cakupan_untuk(pengguna).await?;
    let hasil = CariSantri::new(RepositoriSantriDatabase)
        .jalankan(&kata, &cakupan)
        .await?;
    Ok(Some(hasil))
}

fn galat_kata_kunci(galat: KataKunciTidakSah) -> laravel::Error {
    let (isian, pesan) = match galat {
        KataKunciTidakSah::TanggalLahirWajib => (
            "tanggal_lahir",
            "Isi tanggal lahir untuk mencari dengan nama.",
        ),
        KataKunciTidakSah::TerlaluPendek => ("kata", "Ketik minimal 2 huruf nama."),
        KataKunciTidakSah::NomorTidakValid => ("kata", "Nomor santri tidak valid."),
    };
    let mut galat = InvalidInput::new();
    galat.add(isian, pesan);
    galat.into()
}

fn props_hasil(hasil: &HasilCari) -> Value {
    let santri: Vec<Value> = hasil.santri.iter().map(baris_santri).collect();
    json!({ "santri": santri, "adaLainnya": hasil.ada_lainnya })
}

fn baris_santri(santri: &RingkasanSantri) -> Value {
    json!({
        "id": santri.id,
        "nomor": santri.nomor,
        "nama": santri.nama,
        "jenisKelamin": santri.jenis_kelamin.kode(),
        "tanggalLahir": santri.tanggal_lahir.map(iso),
        "kabkota": santri.nama_kabkota,
    })
}

/// Tanggal untuk halaman: `YYYY-MM-DD`; Vue menampilkannya sebagai DD-MM-YYYY.
pub fn iso(tanggal: Tanggal) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        tanggal.tahun(),
        tanggal.bulan(),
        tanggal.hari()
    )
}
