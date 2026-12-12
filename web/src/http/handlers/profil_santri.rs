//! SAN-05, D-63: profil santri dengan data D-14, status kedatangan, dan riwayat domisili. Di luar
//! cakupan pengguna 404, sama seperti santri yang tidak ada (D-55). Bagian izin menampilkan izin
//! aktif dan alasan izin baru tidak bisa terbit (IZN-01).

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::santri::domain::{
    DataDiriProfil, DomisiliTampil, KedatanganProfil, ProfilSantri, RiwayatDomisili,
    StatusKedatangan,
};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::cari_santri::iso;
use crate::http::handlers::domisili_santri::profil_atau_404;
use crate::http::handlers::izin::{penerbitan_atau_404, props_izin_santri};

pub async fn show(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let profil = profil_atau_404(&id.to_string(), &cakupan).await?;
    let izin = penerbitan_atau_404(&id.to_string(), &cakupan).await?;
    Ok(inertia::render(
        "santri/Profil",
        props! {
            "santri" => props_profil(&profil),
            "bolehUbahKedatangan" => pengguna.is_admin(),
            "izin" => props_izin_santri(&izin)?,
        },
    ))
}

fn props_profil(profil: &ProfilSantri) -> Value {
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
        "dataDiri": props_data_diri(&profil.data_diri),
        "kedatangan": props_kedatangan(&profil.kedatangan),
        "domisili": profil.domisili.as_ref().map(props_domisili),
        "riwayatDomisili": profil.riwayat_domisili.iter().map(props_riwayat).collect::<Vec<_>>(),
    })
}

fn props_data_diri(data: &DataDiriProfil) -> Value {
    json!({
        "nik": data.nik,
        "noHp": data.no_hp,
        "email": data.email,
        "pekerjaan": data.pekerjaan,
    })
}

fn props_kedatangan(kedatangan: &KedatanganProfil) -> Value {
    json!({
        "tanggalMasukPertama": kedatangan.tanggal_masuk_pertama.map(iso),
        "sebelumnya": kedatangan.sebelumnya,
        "perluCek": kedatangan.is_perlu_cek,
        "status": teks_status(kedatangan.status()),
    })
}

/// Status kedatangan dengan istilah D-05.
pub fn teks_status(status: StatusKedatangan) -> String {
    match status {
        StatusKedatangan::BelumPernah => "Belum pernah datang".to_owned(),
        StatusKedatangan::Ke(urutan) => format!("Ke-{urutan}"),
        StatusKedatangan::Sering => "Sering".to_owned(),
    }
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
