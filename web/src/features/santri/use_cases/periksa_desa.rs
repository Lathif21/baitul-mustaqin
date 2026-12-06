//! Pemeriksaan desa domisili, dipakai pendaftaran (SAN-01) dan perubahan domisili (SAN-04).

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::{BidangSantri, GalatBidang};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah, Tingkat};

const DESA_TIDAK_ADA: GalatBidang = GalatBidang::kode(BidangSantri::Desa, "desa_tidak_ada");
const DI_LUAR_WILAYAH: GalatBidang =
    GalatBidang::kode(BidangSantri::Desa, "domisili_di_luar_wilayah");

/// Galat isian di dalam, galat penyimpanan di luar: isian salah tidak menghentikan pemeriksaan
/// isian lain, penyimpanan yang gagal menghentikannya.
pub type HasilPeriksa<T> = Result<Result<T, Vec<GalatBidang>>, GalatPenyimpanan>;

/// Kab/kota desa itu bila desanya ada di data wilayah dan termasuk cakupan (AUTH-03).
pub async fn kabkota_desa(
    wilayah: &impl RepositoriWilayah,
    kode_desa: &KodeWilayah,
    cakupan: &CakupanWilayah,
) -> HasilPeriksa<KodeWilayah> {
    let kabkota = kode_desa.induk().and_then(|kecamatan| kecamatan.induk());
    let Some(kabkota) = kabkota.filter(|_| kode_desa.tingkat() == Tingkat::Desa) else {
        return Ok(Err(vec![DESA_TIDAK_ADA]));
    };
    if wilayah.temukan(kode_desa).await?.is_none() {
        return Ok(Err(vec![DESA_TIDAK_ADA]));
    }
    if !cakupan.is_mencakup(&kabkota) {
        return Ok(Err(vec![DI_LUAR_WILAYAH]));
    }
    Ok(Ok(kabkota))
}
