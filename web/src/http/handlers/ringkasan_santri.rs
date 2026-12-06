use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{DomisiliTampil, ProfilRingkas, RiwayatDomisili};
use crate::features::santri::infrastructure::RepositoriSantriDatabase;
use crate::features::santri::use_cases::LihatRingkasanSantri;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;

/// SAN-03, D-61: ringkasan baca-saja santri; di luar cakupan pengguna 404, sama seperti santri
/// yang tidak ada (D-55). NIK dan no. HP tidak dikirim; riwayat domisili ikut (SAN-04). Profil
/// lengkap menyusul di SAN-05.
pub async fn show(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let profil = LihatRingkasanSantri::new(RepositoriSantriDatabase)
        .jalankan(&id.to_string(), &cakupan)
        .await?;
    let Some(profil) = profil else {
        return Err(laravel::abort(404));
    };
    Ok(inertia::render(
        "santri/Ringkasan",
        props! { "santri" => props_profil(&profil) },
    ))
}

fn props_profil(profil: &ProfilRingkas) -> Value {
    let santri = &profil.santri;
    json!({
        "id": santri.id,
        "nomor": santri.nomor,
        "nama": santri.nama,
        "jenisKelamin": santri.jenis_kelamin.kode(),
        "tempatLahir": profil.tempat_lahir,
        "tanggalLahir": santri.tanggal_lahir.map(iso),
        "statusNik": profil.status_nik.kode(),
        "adaFoto": profil.is_ada_foto,
        "domisili": profil.domisili.as_ref().map(props_domisili),
        "riwayatDomisili": profil.riwayat_domisili.iter().map(props_riwayat).collect::<Vec<_>>(),
    })
}

fn props_domisili(domisili: &DomisiliTampil) -> Value {
    json!({
        "desa": domisili.nama_desa,
        "kecamatan": domisili.nama_kecamatan,
        "kabkota": domisili.nama_kabkota,
        "alamat": domisili.alamat_detail,
        "rt": domisili.rt,
        "rw": domisili.rw,
    })
}

fn props_riwayat(riwayat: &RiwayatDomisili) -> Value {
    json!({
        "domisili": props_domisili(&riwayat.domisili),
        "berlakuSejak": iso(riwayat.berlaku_sejak),
        "berlakuSampai": riwayat.berlaku_sampai.map(iso),
    })
}
