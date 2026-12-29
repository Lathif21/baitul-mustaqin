//! SAN-05, D-82: bagian kedatangan di profil santri. Status menghitung kedatangan sebelumnya dan
//! kedatangan di sistem (KED-03); kedatangan aktif membawa kamar, lama tinggal, dan penitipannya;
//! riwayat terbaru lebih dulu. Dalam cakupan pengguna saja (AUTH-03).

use std::time::SystemTime;

use serde_json::{Value, json};

use crate::features::akun::domain::CakupanWilayah;
use crate::features::kedatangan::domain::{
    BarangTercatat, KedatanganTercatat, LamaTinggal, PenitipanTercatat, RiwayatKedatangan,
    StatusKedatangan,
};
use crate::features::kedatangan::infrastructure::RepositoriRiwayatKedatanganDatabase;
use crate::features::kedatangan::use_cases::LihatRiwayatKedatangan;
use crate::features::santri::domain::KedatanganProfil;
use crate::http::handlers::cari_santri::iso;
use crate::waktu::{ke_timestamp, sekarang};

pub async fn riwayat_kedatangan(
    santri_id: &str,
    cakupan: &CakupanWilayah,
) -> laravel::Result<RiwayatKedatangan> {
    let lihat = LihatRiwayatKedatangan::new(RepositoriRiwayatKedatanganDatabase);
    Ok(lihat.jalankan(santri_id, cakupan).await?)
}

pub fn props_kedatangan(
    kedatangan: &KedatanganProfil,
    riwayat: &RiwayatKedatangan,
) -> laravel::Result<Value> {
    let sekarang = sekarang();
    let sebelumnya = kedatangan.sebelumnya;
    let aktif = riwayat
        .aktif()
        .map(|k| props_aktif(k, sekarang))
        .transpose()?;
    let baris = riwayat.terbaru_dulu(sebelumnya).into_iter();
    let baris = baris.map(|(urutan, k)| props_baris(urutan, k, sekarang));
    Ok(json!({
        "tanggalMasukPertama": kedatangan.tanggal_masuk_pertama.map(iso),
        "sebelumnya": sebelumnya,
        "perluCek": kedatangan.is_perlu_cek,
        "status": teks_status(riwayat.status(sebelumnya)),
        "aktif": aktif,
        "riwayat": baris.collect::<laravel::Result<Vec<_>>>()?,
    }))
}

/// Status kedatangan dengan istilah D-05.
pub fn teks_status(status: StatusKedatangan) -> String {
    match status {
        StatusKedatangan::BelumPernah => "Belum pernah datang".to_owned(),
        StatusKedatangan::Ke(urutan) => format!("Ke-{urutan}"),
        StatusKedatangan::Sering => "Sering".to_owned(),
    }
}

fn props_aktif(kedatangan: &KedatanganTercatat, sekarang: SystemTime) -> laravel::Result<Value> {
    let penitipan = kedatangan
        .penitipan
        .as_ref()
        .map(props_penitipan)
        .transpose()?;
    Ok(json!({
        "kamar": kedatangan.nomor_kamar,
        "waktuMasuk": ke_timestamp(kedatangan.waktu_masuk)?.to_string(),
        "lama": props_lama(kedatangan.lama_tinggal(sekarang)),
        "penitipan": penitipan,
    }))
}

fn props_baris(
    urutan: StatusKedatangan,
    kedatangan: &KedatanganTercatat,
    sekarang: SystemTime,
) -> laravel::Result<Value> {
    let keluar = kedatangan.waktu_keluar.map(ke_timestamp).transpose()?;
    Ok(json!({
        "id": kedatangan.id,
        "urutan": teks_status(urutan),
        "kamar": kedatangan.nomor_kamar,
        "waktuMasuk": ke_timestamp(kedatangan.waktu_masuk)?.to_string(),
        "waktuKeluar": keluar.map(|waktu| waktu.to_string()),
        "lama": props_lama(kedatangan.lama_tinggal(sekarang)),
        "alasanKeluarAwal": kedatangan.alasan_keluar_awal,
        "penitipanId": kedatangan.penitipan_id,
    }))
}

fn props_penitipan(penitipan: &PenitipanTercatat) -> laravel::Result<Value> {
    Ok(json!({
        "loker": penitipan.kode_loker,
        "dititipkanAt": ke_timestamp(penitipan.dititipkan_at)?.to_string(),
        "barang": penitipan.barang.iter().map(props_barang).collect::<Vec<_>>(),
    }))
}

fn props_barang(barang: &BarangTercatat) -> Value {
    json!({ "jenis": barang.jenis, "jumlah": barang.jumlah, "keterangan": barang.keterangan })
}

fn props_lama(lama: LamaTinggal) -> Value {
    json!({ "hari": lama.hari, "jam": lama.jam })
}
