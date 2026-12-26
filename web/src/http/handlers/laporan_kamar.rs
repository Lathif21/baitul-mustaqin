//! LAP-04, D-88: unduh Riwayat Kamar dengan pilihan yang sama dengan halaman riwayat (KMR-02).

use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::akun::infrastructure::Pengguna;
use crate::features::kamar::infrastructure::RepositoriKamarDatabase;
use crate::features::kedatangan::infrastructure::RepositoriPenghuniKamarDatabase;
use crate::features::kedatangan::use_cases::LihatRiwayatKamar;

use crate::features::laporan::use_cases::{
    EksporRiwayatKamar, GagalEkspor, PermintaanRiwayatKamar,
};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::handlers::laporan_pusat::unduhan;
use crate::http::handlers::riwayat_kamar::{IsianRiwayat, pesan_galat, rapikan};
use crate::http::konteks::konteks_oleh;
use crate::waktu::sekarang;

pub async fn ekspor(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Query(isian): Query<IsianRiwayat>,
) -> laravel::Result<Response> {
    let (isian, pilihan) = rapikan(isian, sekarang())?;
    let (kamar_id, label) = (id.to_string(), label(&isian));
    let lihat = LihatRiwayatKamar::new(RepositoriKamarDatabase, RepositoriPenghuniKamarDatabase);
    let ekspor = EksporRiwayatKamar::new(lihat, RepositoriLogDatabase, konteks_oleh(&pengguna));
    let permintaan = PermintaanRiwayatKamar {
        kamar_id: &kamar_id,
        pilihan,
        label: &label,
    };
    let hasil = db::transaction(async |_| Ok(ekspor.jalankan(permintaan).await)).await?;
    match hasil {
        Ok(buku) => unduhan(&buku),
        Err(GagalEkspor::PilihanTidakSah(alasan)) => Ok(Redirect::back()
            .with("galat", pesan_galat(alasan))
            .into_response()),
        Err(GagalEkspor::TidakDitemukan) => Err(laravel::abort(404)),
        Err(galat @ GagalEkspor::Penyimpanan(_)) => Err(galat.into()),
    }
}

/// Waktu atau rentang yang dipilih, sudah berupa tanggal dan jam dari layar.
fn label(isian: &IsianRiwayat) -> String {
    match (&isian.waktu, &isian.dari, &isian.sampai) {
        (Some(waktu), _, _) => waktu.clone(),
        (None, dari, sampai) => format!(
            "{}..{}",
            dari.as_deref().unwrap_or_default(),
            sampai.as_deref().unwrap_or_default()
        ),
    }
}
