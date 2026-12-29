//! Isi aksi perangkat dibaca sesuai jenisnya (D-78, D-79). Isi yang bentuknya salah menjadi
//! `IsiAksi::TidakSah`: aksinya ditolak `isi_tidak_sah` dan tetap disimpan untuk ditinjau.

use std::collections::HashSet;

use aturan::isi_qr::{IsiQr, bedakan_isi_qr};
use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::Value;

use crate::features::kedatangan::domain::{ScanKeluarBaru, ScanMasukBaru};
use crate::features::penitipan::domain::{BarangBaru, CaraAmbil, Pengambilan, PenitipanBaru};
use crate::features::sinkron::domain::{IsiAksi, JenisBarangBaru};

#[derive(Deserialize)]
struct IsiJenisBarangBaru {
    jenis_barang_id: Uuid,
    nama: String,
}

#[derive(Deserialize)]
struct IsiScanMasuk {
    kedatangan_id: Uuid,
    santri_id: Uuid,
    izin_id: Uuid,
    kamar_id: Uuid,
    penitipan: Option<IsiPenitipan>,
}

#[derive(Deserialize)]
struct IsiPenitipan {
    id: Uuid,
    loker_id: Uuid,
    kode_tanda_terima: String,
    barang: Vec<IsiBarang>,
}

#[derive(Deserialize)]
struct IsiBarang {
    id: Uuid,
    jenis_barang_id: Uuid,
    jumlah: u32,
    keterangan: Option<String>,
}

#[derive(Deserialize)]
struct IsiScanKeluar {
    kedatangan_id: Uuid,
    alasan_keluar_awal: Option<String>,
    pengambilan: Option<IsiPengambilan>,
}

#[derive(Deserialize)]
struct IsiPengambilan {
    penitipan_id: Uuid,
    cara_ambil: String,
}

/// Panjang nama jenis barang sama dengan formulir web.
const NAMA_JENIS_BARANG_MAKS: usize = 50;

/// Keterangan barang dan alasan keluar awal (D-80).
const TEKS_BEBAS_MAKS: usize = 500;

pub fn baca_isi(jenis: &str, isi: &Value) -> IsiAksi {
    let hasil = match jenis {
        "jenis_barang_baru" => baca_jenis_barang_baru(isi),
        "scan_masuk" => baca_scan_masuk(isi),
        "scan_keluar" => baca_scan_keluar(isi),
        _ => return IsiAksi::JenisTidakDikenal,
    };
    hasil.unwrap_or(IsiAksi::TidakSah)
}

fn baca_jenis_barang_baru(isi: &Value) -> Option<IsiAksi> {
    let isi = IsiJenisBarangBaru::deserialize(isi).ok()?;
    if isi.nama.trim().chars().count() > NAMA_JENIS_BARANG_MAKS {
        return None;
    }
    Some(IsiAksi::JenisBarangBaru(JenisBarangBaru {
        jenis_barang_id: isi.jenis_barang_id.to_string(),
        nama: isi.nama,
    }))
}

fn baca_scan_masuk(isi: &Value) -> Option<IsiAksi> {
    let isi = IsiScanMasuk::deserialize(isi).ok()?;
    let penitipan = match isi.penitipan {
        Some(penitipan) => Some(baca_penitipan(penitipan)?),
        None => None,
    };
    Some(IsiAksi::ScanMasuk(ScanMasukBaru {
        kedatangan_id: isi.kedatangan_id.to_string(),
        santri_id: isi.santri_id.to_string(),
        izin_id: isi.izin_id.to_string(),
        kamar_id: isi.kamar_id.to_string(),
        penitipan,
    }))
}

/// Penitipan berisi minimal satu barang dengan ID berbeda, dan kode QR `TT-<kode>` (TTP-02).
fn baca_penitipan(isi: IsiPenitipan) -> Option<PenitipanBaru> {
    let kode = isi.kode_tanda_terima;
    let is_kode_sah = matches!(bedakan_isi_qr(&kode), IsiQr::TandaTerima(_)) && kode == kode.trim();
    let id_barang: HashSet<_> = isi.barang.iter().map(|barang| barang.id).collect();
    if !is_kode_sah || isi.barang.is_empty() || id_barang.len() != isi.barang.len() {
        return None;
    }
    let barang = isi
        .barang
        .into_iter()
        .map(baca_barang)
        .collect::<Option<_>>()?;
    Some(PenitipanBaru {
        id: isi.id.to_string(),
        loker_id: isi.loker_id.to_string(),
        kode_tanda_terima: kode,
        barang,
    })
}

fn baca_barang(isi: IsiBarang) -> Option<BarangBaru> {
    if isi.jumlah == 0 || i32::try_from(isi.jumlah).is_err() {
        return None;
    }
    Some(BarangBaru {
        id: isi.id.to_string(),
        jenis_barang_id: isi.jenis_barang_id.to_string(),
        jumlah: isi.jumlah,
        keterangan: teks_bebas(isi.keterangan)?,
    })
}

fn baca_scan_keluar(isi: &Value) -> Option<IsiAksi> {
    let isi = IsiScanKeluar::deserialize(isi).ok()?;
    let pengambilan = match isi.pengambilan {
        Some(ambil) => Some(Pengambilan {
            penitipan_id: ambil.penitipan_id.to_string(),
            cara_ambil: CaraAmbil::dari_kode(&ambil.cara_ambil)?,
        }),
        None => None,
    };
    Some(IsiAksi::ScanKeluar(ScanKeluarBaru {
        kedatangan_id: isi.kedatangan_id.to_string(),
        alasan_keluar_awal: teks_bebas(isi.alasan_keluar_awal)?,
        pengambilan,
    }))
}

/// Teks bebas dirapikan; isian kosong berarti tidak diisi. `None` bila lebih dari batas.
fn teks_bebas(teks: Option<String>) -> Option<Option<String>> {
    let Some(teks) = teks else {
        return Some(None);
    };
    let teks = teks.trim();
    if teks.chars().count() > TEKS_BEBAS_MAKS {
        return None;
    }
    Some((!teks.is_empty()).then(|| teks.to_owned()))
}
