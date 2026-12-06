//! Bagian bersama pindah domisili dan koreksi alamat (SAN-04, D-62): rakitan use case, isian
//! domisili, dan terjemahan galatnya.

use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::features::akun::domain::CakupanWilayah;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::santri::domain::{IsianDomisili, ProfilRingkas};
use crate::features::santri::infrastructure::{
    RepositoriDomisiliDatabase, RepositoriSantriDatabase,
};
use crate::features::santri::use_cases::{GagalUbahDomisili, LihatRingkasanSantri, UbahDomisili};
use crate::features::wilayah::domain::KodeWilayah;
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::features::wilayah::use_cases::Terpilih;
use crate::http::handlers::pendaftaran_santri::isian_tidak_sah;

pub type UbahDomisiliDatabase =
    UbahDomisili<RepositoriWilayahDatabase, RepositoriDomisiliDatabase, RepositoriLogDatabase>;

pub fn ubah_domisili() -> UbahDomisiliDatabase {
    UbahDomisili::new(
        RepositoriWilayahDatabase,
        RepositoriDomisiliDatabase,
        RepositoriLogDatabase,
    )
}

/// Isian domisili dari formulir; teks kosong dirapikan oleh domain.
pub struct AlamatFormulir<'a> {
    pub kode_desa: &'a str,
    pub alamat_detail: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
}

pub fn isian_domisili(form: AlamatFormulir<'_>) -> laravel::Result<IsianDomisili> {
    let Ok(kode_desa) = KodeWilayah::dari(form.kode_desa) else {
        invalid!(kode_desa => "Pilih desa/kelurahan domisili.");
    };
    Ok(IsianDomisili {
        kode_desa,
        alamat_detail: form.alamat_detail,
        rt: form.rt,
        rw: form.rw,
    })
}

/// Santri itu bila ada dan termasuk cakupan; selain itu 404 (D-55).
pub async fn profil_atau_404(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<ProfilRingkas> {
    let profil = LihatRingkasanSantri::new(RepositoriSantriDatabase)
        .jalankan(id, cakupan)
        .await?;
    profil.ok_or_else(|| laravel::abort(404))
}

/// Yang ditampilkan di judul formulir: nama santri saja.
pub fn props_santri(profil: &ProfilRingkas) -> Value {
    let santri = &profil.santri;
    json!({ "id": santri.id, "nama": santri.nama })
}

/// Galat isian kembali ke formulir; santri di luar cakupan 404; galat lain diteruskan (500).
pub fn galat_domisili(galat: laravel::Error) -> laravel::Error {
    match galat.downcast_ref::<GagalUbahDomisili>() {
        Some(GagalUbahDomisili::Isian(bidang)) => isian_tidak_sah(bidang).into(),
        Some(GagalUbahDomisili::SantriTidakDitemukan) => laravel::abort(404),
        Some(GagalUbahDomisili::Penyimpanan(_)) | None => galat,
    }
}

/// Header berisi wilayah yang sudah dipilih (`provinsi,kabkota,kecamatan`, boleh kosong). Formulir
/// santri yang sudah ada tidak memakai query string, agar URL berisi ID santri tidak membawa
/// bagian alamatnya ke log akses (PRIV-01, D-62).
pub const HEADER_PILIHAN_WILAYAH: &str = "x-pilihan-wilayah";

/// Pilihan dari header, atau `None` saat formulir baru dibuka.
pub fn pilihan_dari_header(request: &Request) -> Option<Terpilih> {
    let nilai = request.header(HEADER_PILIHAN_WILAYAH)?;
    let mut kode = nilai
        .split(',')
        .map(|bagian| KodeWilayah::dari(bagian.trim()).ok());
    Some(Terpilih {
        provinsi: kode.next().flatten(),
        kabkota: kode.next().flatten(),
        kecamatan: kode.next().flatten(),
    })
}
