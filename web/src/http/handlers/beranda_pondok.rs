//! Bagian pondok di beranda: jumlah santri di pondok dan izin aktif dalam cakupan pengguna (D-68),
//! dan peringatan 6 minggu untuk Admin saja (KED-05, D-86).

use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::izin::domain::Pembaca;
use crate::features::izin::infrastructure::RepositoriIzinDatabase;
use crate::features::izin::use_cases::HitungIzinAktif;
use crate::features::kedatangan::domain::KedatanganEnamMinggu;
use crate::features::kedatangan::infrastructure::RepositoriBerandaKedatanganDatabase;
use crate::features::kedatangan::use_cases::{HitungKedatanganAktif, LihatPeringatanEnamMinggu};
use crate::waktu::ke_timestamp;

pub(super) async fn props_pondok(pembaca: &Pembaca<'_>) -> laravel::Result<Value> {
    let di_pondok = HitungKedatanganAktif::new(RepositoriBerandaKedatanganDatabase)
        .jalankan(pembaca.cakupan)
        .await?;
    let izin_aktif = HitungIzinAktif::new(RepositoriIzinDatabase)
        .jalankan(pembaca)
        .await?;
    Ok(json!({ "sedangDiPondok": di_pondok, "izinAktif": izin_aktif }))
}

/// DPD menerima `null`: peringatan 6 minggu hanya untuk Admin (KED-05).
pub(super) async fn peringatan_untuk(
    pengguna: &Pengguna,
    pembaca: &Pembaca<'_>,
) -> laravel::Result<Option<Vec<Value>>> {
    if !pengguna.is_admin() {
        return Ok(None);
    }
    let peringatan = LihatPeringatanEnamMinggu::new(RepositoriBerandaKedatanganDatabase)
        .jalankan(pembaca.sekarang, pembaca.cakupan)
        .await?;
    let baris = peringatan.iter().map(props_peringatan);
    Ok(Some(baris.collect::<laravel::Result<Vec<_>>>()?))
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_peringatan(baris: &KedatanganEnamMinggu) -> laravel::Result<Value> {
    let kedatangan = &baris.kedatangan;
    Ok(json!({
        "santriId": kedatangan.santri_id,
        "nomor": kedatangan.nomor_santri,
        "nama": kedatangan.nama,
        "kamar": kedatangan.nomor_kamar,
        "waktuMasuk": ke_timestamp(kedatangan.waktu_masuk)?.to_string(),
        "peringatan": baris.peringatan.kode(),
        "lewatHari": baris.peringatan.lewat_hari(),
    }))
}
