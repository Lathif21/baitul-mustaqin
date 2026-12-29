//! IMP-01: Admin mengunggah file data lama; job antrean membacanya, halaman menampilkan
//! kemajuannya. Nama file hanya tampil di halaman, tidak di URL atau log (PRIV-03).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::impor::domain::{BarisGagal, BarisPerluCek, RingkasanBatch};
use crate::features::impor::infrastructure::{
    AntreanImporDatabase, PenyimpanFileImporDisk, RepositoriImporDatabase,
};
use crate::features::impor::use_cases::{
    DaftarBatchImpor, FileUnggahan, LihatKemajuanImpor, MulaiImpor, PortMulaiImpor,
};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::konteks::konteks_oleh;
use crate::waktu::ke_timestamp;

/// Isi file baru dikenali oleh job; validasi di sini cukup ekstensi dan ukuran (D-64).
#[laravel::input]
#[validate(anyone)]
pub struct FormulirImpor {
    #[validate(
        required.message("Pilih file Excel data lama."),
        extensions("xls", "xlsx").message("File harus .xls atau .xlsx."),
        max_kilobytes(10240).message("File maksimal 10 MB.")
    )]
    file: UploadedFile,
}

pub async fn index() -> laravel::Result<Page> {
    let batch = DaftarBatchImpor::new(RepositoriImporDatabase)
        .jalankan()
        .await?;
    let batch = batch
        .iter()
        .map(props_batch)
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(inertia::render("impor/Daftar", props! { "batch" => batch }))
}

/// Batch, log, dan job tercatat dalam satu transaksi; job baru berjalan setelah commit.
pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Valid(form): Valid<FormulirImpor>,
) -> laravel::Result<Redirect> {
    let unggahan = FileUnggahan {
        nama_file: form.file.client_name().to_owned(),
        isi: form.file.bytes().await?,
    };
    let konteks = konteks_oleh(&pengguna);
    let mulai = MulaiImpor::new(PortMulaiImpor {
        file: PenyimpanFileImporDisk,
        impor: RepositoriImporDatabase,
        log: RepositoriLogDatabase,
        antrean: AntreanImporDatabase,
    });
    let id = db::transaction(async |_| Ok(mulai.jalankan(&unggahan, &konteks).await?)).await?;
    Ok(Redirect::to(format!("/impor/{id}")))
}

pub async fn show(Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let kemajuan = LihatKemajuanImpor::new(RepositoriImporDatabase)
        .jalankan(&id.to_string())
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let gagal: Vec<Value> = kemajuan.baris_gagal.iter().map(props_baris_gagal).collect();
    let perlu_cek: Vec<Value> = kemajuan
        .baris_perlu_cek
        .iter()
        .map(props_perlu_cek)
        .collect();
    Ok(inertia::render(
        "impor/Kemajuan",
        props! {
            "batch" => props_batch(&kemajuan.batch)?,
            "barisGagal" => gagal,
            "barisPerluCek" => perlu_cek,
        },
    ))
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_batch(batch: &RingkasanBatch) -> laravel::Result<Value> {
    Ok(json!({
        "id": batch.id,
        "namaFile": batch.nama_file,
        "status": batch.status.kode(),
        "sedangDibaca": batch.sedang_dibaca,
        "sedangDisimpan": batch.sedang_disimpan,
        "dibuat": ke_timestamp(batch.dibuat)?.to_string(),
        "jumlahBaris": batch.jumlah_baris,
        "barisDibaca": batch.baris_dibaca,
        "terbaca": batch.hitungan.terbaca,
        "baru": batch.hitungan.baru,
        "perluCek": batch.hitungan.perlu_cek,
        "diperbarui": batch.hitungan.diperbarui,
        "gagal": batch.hitungan.gagal,
        "tanggalLahirPerluDilengkapi": batch.hitungan.tanggal_lahir_perlu_dilengkapi,
        "kabkotaBelumCocok": batch.hitungan.kabkota_belum_cocok,
        "alasanGagal": batch.alasan_gagal,
    }))
}

fn props_baris_gagal(baris: &BarisGagal) -> Value {
    json!({ "nomorBaris": baris.nomor_baris, "alasan": baris.alasan })
}

/// ID santri untuk tautan ke profilnya; URL hanya berisi UUID (PRIV-03).
fn props_perlu_cek(baris: &BarisPerluCek) -> Value {
    json!({
        "nomorBaris": baris.nomor_baris,
        "alasan": baris.alasan,
        "santriId": baris.santri_id,
    })
}
