//! SAN-04, D-62: pindah domisili menambah riwayat dengan tanggal berlaku.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::bersama::Tanggal;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::use_cases::{HasilPindah, IsianPindah, Pelaku};
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::features::wilayah::use_cases::PilihanWilayah;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;
use crate::http::handlers::domisili_santri::{
    AlamatFormulir, galat_domisili, isian_domisili, pilihan_dari_header, profil_atau_404,
    props_santri, ubah_domisili,
};
use crate::http::handlers::santri_baru::props_wilayah;
use crate::http::konteks::konteks_oleh;
use crate::waktu::{ke_tanggal, sekarang};

#[laravel::input]
#[validate(anyone)]
pub struct FormulirPindah {
    #[validate(
        required.message("Tanggal pindah wajib diisi."),
        date.message("Tanggal harus DD-MM-YYYY.")
    )]
    tanggal_pindah: Date,
    #[validate(required.message("Pilih desa/kelurahan domisili."))]
    kode_desa: String,
    alamat_detail: Option<String>,
    rt: Option<String>,
    rw: Option<String>,
}

/// Desa tujuan bebas dipilih, juga oleh DPD (D-62); halaman memperingatkan DPD bila kab/kota
/// tujuan di luar wilayahnya.
pub async fn create(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    request: Request,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let profil = profil_atau_404(&id.to_string(), &cakupan).await?;
    let daftar = PilihanWilayah::new(RepositoriWilayahDatabase)
        .jalankan(
            &pilihan_dari_header(&request).unwrap_or_default(),
            &CakupanWilayah::Semua,
        )
        .await?;
    Ok(inertia::render(
        "santri/PindahDomisili",
        props! {
            "santri" => props_santri(&profil),
            "wilayah" => props_wilayah(&daftar),
            "kabkotaPengguna" => cakupan.kode_kabkota().map(|kode| kode.nilai().to_owned()),
            "hariIni" => iso(Tanggal::wib_pada(sekarang())),
        },
    ))
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirPindah>,
) -> laravel::Result<Redirect> {
    let isian = isian_pindah(id.to_string(), form)?;
    let (cakupan, konteks) = (cakupan_untuk(&pengguna).await?, konteks_oleh(&pengguna));
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan: &cakupan,
    };
    let ubah = ubah_domisili();
    let hasil = db::transaction(async |_| Ok(ubah.pindah(&isian, &pelaku).await?)).await;
    Ok(arah_setelah_pindah(
        &isian.santri_id,
        &hasil.map_err(galat_domisili)?,
    ))
}

/// Santri yang pindah ke luar wilayah DPD tidak lagi bisa dibuka olehnya: kembali ke pencarian.
fn arah_setelah_pindah(santri_id: &str, hasil: &HasilPindah) -> Redirect {
    if hasil.is_keluar_wilayah {
        let pesan = "Pindah domisili tersimpan. Santri kini di luar wilayah Anda.";
        return Redirect::to("/santri/cari").with("status", pesan);
    }
    Redirect::to(format!("/santri/{santri_id}")).with("status", "Pindah domisili tersimpan.")
}

fn isian_pindah(santri_id: String, form: FormulirPindah) -> laravel::Result<IsianPindah> {
    let Ok(tanggal_pindah) = ke_tanggal(form.tanggal_pindah) else {
        invalid!(tanggal_pindah => "Tanggal harus DD-MM-YYYY.");
    };
    let domisili = isian_domisili(AlamatFormulir {
        kode_desa: &form.kode_desa,
        alamat_detail: form.alamat_detail,
        rt: form.rt,
        rw: form.rw,
    })?;
    Ok(IsianPindah {
        santri_id,
        tanggal_pindah,
        domisili,
    })
}
