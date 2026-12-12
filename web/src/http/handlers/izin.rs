//! IZN-01, IZN-02: DPD (wilayahnya) dan Admin (semua) menerbitkan dan membatalkan izin. Santri
//! atau izin di luar cakupan 404 (D-55); URL hanya berisi ID.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::bersama::KodeKesalahan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::izin::domain::{IzinAktif, IzinDitolak, Pembaca};
use crate::features::izin::infrastructure::{KedatanganBelumAda, RepositoriIzinDatabase};
use crate::features::izin::use_cases::{
    BatalkanIzin, GagalBatalkanIzin, GagalTerbitkanIzin, Pelaku, PenerbitanSiap, SiapkanPenerbitan,
    TerbitkanIzin,
};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;
use crate::http::konteks::konteks_oleh;
use crate::waktu::{ke_timestamp, sekarang};

/// Formulir penerbitan dengan alasan penolakan dan peringatan jeda (D-20).
pub async fn create(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let siap = penerbitan_atau_404(&id.to_string(), &cakupan).await?;
    let santri = &siap.santri;
    Ok(inertia::render(
        "izin/Terbitkan",
        props! {
            "santri" => json!({
                "id": santri.id,
                "nomor": santri.nomor,
                "nama": santri.nama,
                "kabkota": santri.nama_kabkota,
            }),
            "izin" => props_izin_santri(&siap)?,
            "bolehMasuk" => siap.boleh_masuk.map(iso),
        },
    ))
}

/// Izin dan lognya dalam satu transaksi; kembali ke profil santri dengan pesan.
pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (santri_id, cakupan) = (id.to_string(), cakupan_untuk(&pengguna).await?);
    let konteks = konteks_oleh(&pengguna);
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan: &cakupan,
    };
    let terbitkan = TerbitkanIzin::new(
        RepositoriIzinDatabase,
        KedatanganBelumAda,
        RepositoriLogDatabase,
    );
    let hasil = db::transaction(async |_| Ok(terbitkan.jalankan(&santri_id, &pelaku).await?));
    let profil = format!("/santri/{santri_id}");
    match galat_terbit(hasil.await)? {
        None => Ok(Redirect::to(profil).with("status", "Izin terbit dan berlaku 30 hari.")),
        Some(pesan) => Ok(Redirect::to(profil).with("galat", pesan)),
    }
}

/// Penolakan menjadi pesan untuk pengguna; santri yang tidak ditemukan menjadi 404.
fn galat_terbit(hasil: laravel::Result<String>) -> laravel::Result<Option<&'static str>> {
    let Err(galat) = hasil else {
        return Ok(None);
    };
    match galat.downcast_ref::<GagalTerbitkanIzin>() {
        Some(GagalTerbitkanIzin::Ditolak(alasan)) => Ok(Some(pesan_penolakan(*alasan))),
        Some(GagalTerbitkanIzin::SantriTidakDitemukan) => Err(laravel::abort(404)),
        Some(GagalTerbitkanIzin::Penyimpanan(_)) | None => Err(galat),
    }
}

pub async fn batalkan(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (izin_id, cakupan) = (id.to_string(), cakupan_untuk(&pengguna).await?);
    let konteks = konteks_oleh(&pengguna);
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan: &cakupan,
    };
    let batalkan = BatalkanIzin::new(RepositoriIzinDatabase, RepositoriLogDatabase);
    let hasil = db::transaction(async |_| Ok(batalkan.jalankan(&izin_id, &pelaku).await?)).await;
    match hasil {
        Ok(santri_id) => {
            let profil = format!("/santri/{santri_id}");
            Ok(Redirect::to(profil).with("status", "Izin dibatalkan."))
        }
        Err(galat) => galat_batal(galat),
    }
}

fn galat_batal(galat: laravel::Error) -> laravel::Result<Redirect> {
    match galat.downcast_ref::<GagalBatalkanIzin>() {
        Some(GagalBatalkanIzin::IzinTidakDitemukan) => Err(laravel::abort(404)),
        Some(GagalBatalkanIzin::IzinTidakAktif) => {
            let pesan = "Izin sudah tidak aktif: sudah dipakai, kedaluwarsa, atau dibatalkan.";
            Ok(Redirect::back().with("galat", pesan))
        }
        Some(GagalBatalkanIzin::Penyimpanan(_)) | None => Err(galat),
    }
}

pub async fn penerbitan_atau_404(
    santri_id: &str,
    cakupan: &CakupanWilayah,
) -> laravel::Result<PenerbitanSiap> {
    let siap = SiapkanPenerbitan::new(RepositoriIzinDatabase, KedatanganBelumAda)
        .jalankan(
            santri_id,
            &Pembaca {
                cakupan,
                sekarang: sekarang(),
            },
        )
        .await?;
    siap.ok_or_else(|| laravel::abort(404))
}

/// Izin aktif santri dan alasan izin baru tidak bisa terbit, untuk profil dan formulir.
pub fn props_izin_santri(siap: &PenerbitanSiap) -> laravel::Result<Value> {
    let penolakan = siap
        .penolakan
        .map(|alasan| json!({ "kode": alasan.kode(), "pesan": pesan_penolakan(alasan) }));
    Ok(json!({
        "aktif": siap.santri.izin_aktif.as_ref().map(props_izin_aktif).transpose()?,
        "penolakan": penolakan,
    }))
}

fn props_izin_aktif(izin: &IzinAktif) -> laravel::Result<Value> {
    Ok(json!({
        "id": izin.id,
        "diterbitkanAt": ke_timestamp(izin.diterbitkan_at)?.to_string(),
        "kedaluwarsaAt": ke_timestamp(izin.kedaluwarsa_at)?.to_string(),
    }))
}

fn pesan_penolakan(alasan: IzinDitolak) -> &'static str {
    match alasan {
        IzinDitolak::SantriDiPondok => {
            "Santri sedang di pondok. Izin baru bisa terbit setelah scan keluar."
        }
        IzinDitolak::IzinAktifSudahAda => "Santri masih punya izin aktif.",
        IzinDitolak::NikBelumValid => "NIK santri belum valid. Lengkapi NIK lebih dulu.",
        IzinDitolak::DpdBelumAda => {
            "DPD kab/kota domisili santri belum ada. Minta Admin membuat akun DPD-nya."
        }
    }
}
