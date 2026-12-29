//! D-101: Admin menghapus data pribadi santri atas permintaan (hak hapus UU PDP). Hanya di grup
//! Admin; santri yang tidak ada 404. Foto dihapus dari disk setelah transaksi berhasil.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::santri::domain::{PenghalangHapus, PenyimpanFoto};
use crate::features::santri::infrastructure::{
    PenyimpanFotoDisk, RepositoriHapusSantriDatabase, RepositoriKunciDihapusDatabase,
};
use crate::features::santri::use_cases::{GagalHapusSantri, HapusDataPribadi};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::domisili_santri::profil_atau_404;
use crate::http::konteks::konteks_oleh;

/// Halaman konfirmasi: hanya nama dan nomor santri, agar Admin yakin santrinya benar.
pub async fn create(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let santri = profil_atau_404(&id.to_string(), &cakupan).await?.santri;
    let props = json!({ "id": santri.id, "nomor": santri.nomor, "nama": santri.nama });
    Ok(inertia::render(
        "santri/Hapus",
        props! { "santri" => props },
    ))
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let (id, konteks) = (id.to_string(), konteks_oleh(&pengguna));
    let hapus = HapusDataPribadi::new(
        RepositoriHapusSantriDatabase,
        RepositoriKunciDihapusDatabase,
        RepositoriLogDatabase,
    );
    let hasil = db::transaction(async |_| Ok(hapus.jalankan(&id, &konteks).await?)).await;
    let hasil = hasil.map_err(galat_hapus)?;
    if let Some(foto) = hasil.foto_lama {
        // File yatim tidak memuat data yang bisa dibuka lewat aplikasi; penghapusan tetap sah.
        PenyimpanFotoDisk.hapus(&foto).await.ok();
    }
    Ok(Redirect::to("/santri").with("status", "Data pribadi santri dihapus."))
}

/// Penolakan kembali ke halaman konfirmasi; santri yang tidak ada 404; galat lain 500.
fn galat_hapus(galat: laravel::Error) -> laravel::Error {
    match galat.downcast_ref::<GagalHapusSantri>() {
        Some(GagalHapusSantri::Ditolak(penghalang)) => {
            let mut isian = InvalidInput::new();
            isian.add("hapus", pesan(*penghalang));
            isian.into()
        }
        Some(GagalHapusSantri::SantriTidakDitemukan) => laravel::abort(404),
        Some(GagalHapusSantri::Penyimpanan(_)) | None => galat,
    }
}

fn pesan(penghalang: PenghalangHapus) -> &'static str {
    match penghalang {
        PenghalangHapus::KedatanganAktif => {
            "Santri masih di pondok. Catat scan keluar dulu sebelum menghapus datanya."
        }
        PenghalangHapus::PenitipanAktif => {
            "Barang titipan santri belum diambil. Selesaikan penitipan dulu."
        }
        PenghalangHapus::IzinAktif => "Izin santri masih aktif. Batalkan izinnya dulu.",
    }
}
