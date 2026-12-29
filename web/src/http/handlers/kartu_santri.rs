//! KRT-01, KRT-02, OP-05, OP-06: Admin membuka kartu santri dari profil lalu mencetaknya lewat
//! dialog cetak browser. Tombol Cetak mencatat log dulu, baru halaman membuka dialog cetak.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::kartu::domain::{AlasanTidakBisaCetak, GagalKartu, IsiKartu};
use crate::features::kartu::infrastructure::{RepositoriKartuDatabase, qr_nomor_santri};
use crate::features::kartu::use_cases::{CatatCetakKartu, LihatKartu};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;
use crate::http::konteks::konteks_oleh;

pub async fn show(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let lihat = LihatKartu::new(RepositoriKartuDatabase);
    let isi = lihat.jalankan(&id.to_string(), &cakupan).await;
    let isi = isi.map_err(galat_tanpa_pesan)?;
    let alasan: Vec<&str> = isi
        .alasan_tidak_bisa_cetak()
        .into_iter()
        .map(pesan)
        .collect();
    Ok(inertia::render(
        "santri/Kartu",
        props! { "kartu" => props_kartu(&isi)?, "alasan" => alasan },
    ))
}

pub async fn cetak(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (cakupan, id) = (cakupan_untuk(&pengguna).await?, id.to_string());
    let catat = CatatCetakKartu::new(
        RepositoriKartuDatabase,
        RepositoriLogDatabase,
        konteks_oleh(&pengguna),
    );
    let hasil = db::transaction(async |_| Ok(catat.jalankan(&id, &cakupan).await)).await?;
    match hasil {
        Ok(()) => Ok(Redirect::back().with("status", "Cetak kartu dicatat.")),
        Err(GagalKartu::TidakBisaCetak(alasan)) => {
            let teks: Vec<&str> = alasan.into_iter().map(pesan).collect();
            invalid!(kartu => teks.join(" "))
        }
        Err(galat) => Err(galat_tanpa_pesan(galat)),
    }
}

fn pesan(alasan: AlasanTidakBisaCetak) -> &'static str {
    match alasan {
        AlasanTidakBisaCetak::NomorSantriBelumAda => "Nomor santri belum ada.",
        AlasanTidakBisaCetak::FotoBelumAda => "Foto santri belum ada.",
    }
}

/// Santri yang tidak ada menjadi 404; kegagalan lain menjadi 500.
fn galat_tanpa_pesan(galat: GagalKartu) -> laravel::Error {
    match galat {
        GagalKartu::SantriTidakDitemukan => laravel::abort(404),
        GagalKartu::TidakBisaCetak(_) | GagalKartu::Penyimpanan(_) => galat.into(),
    }
}

/// Hanya isi yang dicetak di kartu (D-23); NIK, no. HP, dan email tidak dikirim.
fn props_kartu(isi: &IsiKartu) -> laravel::Result<Value> {
    let qr = isi.nomor.as_deref().map(qr_nomor_santri).transpose()?;
    Ok(json!({
        "santriId": isi.santri_id,
        "nomor": isi.nomor,
        "nama": isi.nama,
        "jenisKelamin": isi.jenis_kelamin.kode(),
        "tempatLahir": isi.tempat_lahir,
        "tanggalLahir": isi.tanggal_lahir.map(iso),
        "pekerjaan": isi.pekerjaan,
        "alamat": isi.alamat.baris(),
        "adaFoto": isi.is_ada_foto,
        "qr": qr,
    }))
}
