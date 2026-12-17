//! Beranda (D-66, D-68): ringkasan santri dan pondok dalam cakupan pengguna (D-55), lalu
//! aktivitas terakhir dan peringatan 6 minggu (KED-05) untuk Admin saja. Query string hanya
//! berisi tahun grafik.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::bersama::Tanggal;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::izin::domain::Pembaca;
use crate::features::log::domain::{BarisLog, FilterLog};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::log::use_cases::LihatLog;
use crate::features::santri::domain::{
    BATAS_DAFTAR_BERANDA, JumlahWilayah, RingkasanBeranda, SantriBaruTerakhir,
};
use crate::features::santri::infrastructure::RepositoriRingkasanBerandaDatabase;
use crate::features::santri::use_cases::{LihatRingkasanBeranda, PermintaanBeranda};
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::beranda_pondok::{peringatan_untuk, props_pondok};
use crate::waktu::{ke_timestamp, sekarang};

/// Tahun yang tidak valid diabaikan; tahun di luar pilihan diganti tahun ini oleh use case.
#[laravel::query]
pub struct PilihanBeranda {
    tahun: Option<i32>,
}

#[laravel::auth::page(home)]
pub async fn show(
    pengguna: Authenticated<Pengguna>,
    Query(pilihan): Query<PilihanBeranda>,
) -> laravel::Result<Page> {
    let cakupan = cakupan_untuk(&pengguna).await?;
    let pembaca = Pembaca {
        cakupan: &cakupan,
        sekarang: sekarang(),
    };
    Ok(inertia::render(
        "Beranda",
        props! {
            "ringkasan" => ringkasan_untuk(&pembaca, pilihan.tahun).await?,
            "pondok" => props_pondok(&pembaca).await?,
            "peringatanEnamMinggu" => peringatan_untuk(&pengguna, &pembaca).await?,
            "aktivitas" => aktivitas_untuk(&pengguna).await?,
        },
    ))
}

async fn ringkasan_untuk(pembaca: &Pembaca<'_>, tahun: Option<i32>) -> laravel::Result<Value> {
    let permintaan = PermintaanBeranda {
        hari_ini: Tanggal::wib_pada(pembaca.sekarang),
        tahun,
    };
    let ringkasan = LihatRingkasanBeranda::new(RepositoriRingkasanBerandaDatabase)
        .jalankan(&permintaan, pembaca.cakupan)
        .await?;
    props_ringkasan(&ringkasan)
}

/// Aktivitas hanya untuk Admin (D-68); DPD menerima `null`.
async fn aktivitas_untuk(pengguna: &Pengguna) -> laravel::Result<Option<Vec<Value>>> {
    if !pengguna.is_admin() {
        return Ok(None);
    }
    Ok(Some(aktivitas_terakhir().await?))
}

fn props_ringkasan(ringkasan: &RingkasanBeranda) -> laravel::Result<Value> {
    let angka = &ringkasan.angka;
    let santri_baru = ringkasan.santri_baru_terakhir.iter().map(props_santri_baru);
    Ok(json!({
        "total": angka.total,
        "putra": angka.putra,
        "putri": angka.putri,
        "belumLengkap": angka.belum_lengkap,
        "bulanIni": ringkasan.didaftarkan_bulan_ini,
        "bulanLalu": ringkasan.didaftarkan_bulan_lalu,
        "grafik": {
            "tahun": ringkasan.tahun_grafik.terpilih,
            "pilihanTahun": ringkasan.tahun_grafik.pilihan,
            "perBulan": ringkasan.pendaftaran_per_bulan,
        },
        "sebaran": {
            "tingkat": ringkasan.tingkat_sebaran.kode(),
            "wilayah": ringkasan.sebaran.iter().map(props_wilayah).collect::<Vec<_>>(),
        },
        "santriBaru": santri_baru.collect::<laravel::Result<Vec<_>>>()?,
    }))
}

fn props_wilayah(wilayah: &JumlahWilayah) -> Value {
    json!({ "nama": wilayah.nama, "jumlah": wilayah.jumlah })
}

/// Waktu dikirim dalam UTC (ISO 8601); halaman menampilkannya dalam WIB.
fn props_santri_baru(santri: &SantriBaruTerakhir) -> laravel::Result<Value> {
    Ok(json!({
        "id": santri.id,
        "nomor": santri.nomor,
        "nama": santri.nama,
        "kabkota": santri.nama_kabkota,
        "waktu": ke_timestamp(santri.didaftarkan)?.to_string(),
    }))
}

/// Entri log terbaru tanpa entitas dan alasan: cukup untuk melihat apa yang baru terjadi.
async fn aktivitas_terakhir() -> laravel::Result<Vec<Value>> {
    let halaman = LihatLog::new(RepositoriLogDatabase)
        .jalankan(&FilterLog::default(), 1)
        .await?;
    let terakhir = halaman.baris.iter().take(BATAS_DAFTAR_BERANDA);
    terakhir.map(props_aktivitas).collect()
}

fn props_aktivitas(baris: &BarisLog) -> laravel::Result<Value> {
    Ok(json!({
        "waktu": ke_timestamp(baris.waktu)?.to_string(),
        "pelaku": baris.username_pelaku,
        "aksi": baris.aksi,
    }))
}
