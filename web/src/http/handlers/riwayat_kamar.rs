//! KMR-02, D-87: riwayat penghuni kamar untuk Admin, pada waktu tertentu atau rentang tanggal WIB.
//! Ekspornya (LAP-04) memakai isian yang sama, lewat `laporan_kamar`.

use std::time::SystemTime;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::features::kamar::domain::GagalSimpanKamar;
use crate::features::kamar::infrastructure::RepositoriKamarDatabase;
use crate::features::kedatangan::domain::{PenghuniKamar, PilihanRiwayat, PilihanTidakSah};
use crate::features::kedatangan::infrastructure::RepositoriPenghuniKamarDatabase;
use crate::features::kedatangan::use_cases::{LihatRiwayatKamar, RiwayatKamar};
use crate::waktu::{ke_menit_wib, ke_tanggal, ke_timestamp, sekarang};

/// Isian dari URL apa adanya, agar isian yang salah bisa dijelaskan di layar.
#[laravel::query]
pub struct IsianRiwayat {
    pub(super) mode: Option<String>,
    pub(super) waktu: Option<String>,
    pub(super) dari: Option<String>,
    pub(super) sampai: Option<String>,
}

pub async fn show(
    Params(id): Params<Uuid>,
    Query(isian): Query<IsianRiwayat>,
) -> laravel::Result<Page> {
    let (isian, pilihan) = rapikan(isian, sekarang())?;
    let lihat = LihatRiwayatKamar::new(RepositoriKamarDatabase, RepositoriPenghuniKamarDatabase);
    let riwayat = lihat.jalankan(&id.to_string(), pilihan).await;
    let riwayat = riwayat.map_err(galat_kamar)?;
    Ok(inertia::render(
        "kamar/Riwayat",
        props! {
            "kamar" => json!({ "id": riwayat.kamar.id, "nomor": riwayat.kamar.nomor }),
            "pilihan" => props_pilihan(&isian),
            "penghuni" => props_penghuni(&riwayat)?,
            "galat" => riwayat.penghuni.as_ref().err().copied().map(pesan_galat),
        },
    ))
}

/// Tanpa isian waktu, yang dipakai saat ini (penghuni sekarang).
pub(super) fn rapikan(
    mut isian: IsianRiwayat,
    sekarang: SystemTime,
) -> laravel::Result<(IsianRiwayat, Result<PilihanRiwayat, PilihanTidakSah>)> {
    if isian.mode.as_deref() == Some("rentang") {
        isian.waktu = None;
        let pilihan = rentang(isian.dari.as_deref(), isian.sampai.as_deref());
        return Ok((isian, pilihan));
    }
    isian.mode = Some("waktu".to_owned());
    (isian.dari, isian.sampai) = (None, None);
    let waktu = isian.waktu.get_or_insert(ke_menit_wib(sekarang)?);
    let pilihan = crate::waktu::dari_menit_wib(waktu).ok_or(PilihanTidakSah::IsianTidakTerbaca);
    Ok((isian, pilihan.map(PilihanRiwayat::PadaWaktu)))
}

fn rentang(dari: Option<&str>, sampai: Option<&str>) -> Result<PilihanRiwayat, PilihanTidakSah> {
    let tanggal = |teks: Option<&str>| {
        let tanggal: Option<Date> = teks.and_then(|teks| teks.trim().parse().ok());
        tanggal
            .and_then(|tanggal| ke_tanggal(tanggal).ok())
            .ok_or(PilihanTidakSah::IsianTidakTerbaca)
    };
    Ok(PilihanRiwayat::Rentang {
        dari: tanggal(dari)?,
        sampai: tanggal(sampai)?,
    })
}

fn props_pilihan(isian: &IsianRiwayat) -> Value {
    json!({
        "mode": isian.mode,
        "waktu": isian.waktu,
        "dari": isian.dari,
        "sampai": isian.sampai,
    })
}

fn props_penghuni(riwayat: &RiwayatKamar) -> laravel::Result<Vec<Value>> {
    let penghuni = riwayat.penghuni.as_deref().unwrap_or_default();
    penghuni.iter().map(props_satu).collect()
}

fn props_satu(penghuni: &PenghuniKamar) -> laravel::Result<Value> {
    let keluar = penghuni.waktu_keluar.map(ke_timestamp).transpose()?;
    Ok(json!({
        "kedatanganId": penghuni.kedatangan_id,
        "santriId": penghuni.santri_id,
        "nomor": penghuni.nomor_santri,
        "nama": penghuni.nama,
        "kabkota": penghuni.nama_kabkota,
        "waktuMasuk": ke_timestamp(penghuni.waktu_masuk)?.to_string(),
        "waktuKeluar": keluar.map(|waktu| waktu.to_string()),
    }))
}

pub(super) fn pesan_galat(alasan: PilihanTidakSah) -> &'static str {
    match alasan {
        PilihanTidakSah::IsianTidakTerbaca => "Isi waktu dengan benar.",
        PilihanTidakSah::SampaiSebelumDari => "Tanggal sampai tidak boleh sebelum tanggal dari.",
        PilihanTidakSah::TerlaluPanjang => "Rentang paling panjang 31 hari.",
    }
}

/// Kamar yang tidak ada menjadi 404; kegagalan lain menjadi 500.
fn galat_kamar(galat: GagalSimpanKamar) -> laravel::Error {
    match galat {
        GagalSimpanKamar::TidakDitemukan => laravel::abort(404),
        GagalSimpanKamar::NomorSudahAda | GagalSimpanKamar::Penyimpanan(_) => galat.into(),
    }
}
