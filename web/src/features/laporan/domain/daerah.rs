//! Laporan Daerah (LAP-02, D-13, D-34, D-88): santri di kab/kota terpilih. Dengan periode, santri
//! yang masuk dalam periode menurut domisili saat kedatangan; tanpa periode, semua santri menurut
//! domisili terkini.

use std::time::SystemTime;

use crate::bersama::Tanggal;
use crate::features::kedatangan::domain::StatusKedatangan;
use crate::features::santri::domain::JenisKelamin;

use super::buku::{Buku, Lembar, Sel};
use super::periode::Periode;
use super::pusat::{label_jenis_kelamin, label_status};

/// Bagian alamat dari domisili yang dipakai laporan; desa dan kecamatan kosong untuk data lama
/// yang desanya belum cocok.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct AlamatLaporan {
    pub alamat_detail: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub desa: Option<String>,
    pub kecamatan: Option<String>,
    pub kabkota: String,
    pub provinsi: String,
}

impl AlamatLaporan {
    /// Misalnya `Jl. Melati 5, RT 001/RW 002, Desa, Kecamatan, Kabupaten Malang, Jawa Timur`.
    pub fn lengkap(&self) -> String {
        let rt_rw = match (&self.rt, &self.rw) {
            (Some(rt), Some(rw)) => Some(format!("RT {rt}/RW {rw}")),
            (Some(rt), None) => Some(format!("RT {rt}")),
            (None, Some(rw)) => Some(format!("RW {rw}")),
            (None, None) => None,
        };
        let bagian = [&self.alamat_detail, &rt_rw, &self.desa, &self.kecamatan];
        let mut isi: Vec<&str> = bagian.into_iter().flatten().map(String::as_str).collect();
        isi.extend([self.kabkota.as_str(), self.provinsi.as_str()]);
        isi.retain(|teks| !teks.trim().is_empty());
        isi.join(", ")
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct SantriDaerah {
    pub nomor_santri: Option<String>,
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tanggal_lahir: Option<Tanggal>,
    pub alamat: AlamatLaporan,
    pub no_hp: Option<String>,
    pub email: Option<String>,
    pub masuk_terakhir: Option<SystemTime>,
    pub keluar_terakhir: Option<SystemTime>,
    pub sebelumnya: Option<u32>,
    pub jumlah_di_sistem: u32,
}

/// Isi tidak ditampilkan di Debug: berisi data pribadi (PRIV-01).
impl std::fmt::Debug for SantriDaerah {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SantriDaerah(..)")
    }
}

impl SantriDaerah {
    /// Status sesudah semua kedatangan; tanpa kedatangan sama sekali "Belum ada kedatangan".
    pub fn status(&self) -> StatusKedatangan {
        let urutan = aturan::kedatangan::urutan_kedatangan(self.sebelumnya, self.jumlah_di_sistem);
        StatusKedatangan::dari_urutan(urutan)
    }
}

const KOLOM: [&str; 10] = [
    "Nomor santri",
    "Nama",
    "Jenis kelamin",
    "Tanggal lahir",
    "Alamat lengkap",
    "No. HP",
    "Email",
    "Waktu masuk terakhir",
    "Waktu keluar terakhir",
    "Status kedatangan",
];

/// `kabkota` berisi kode kab/kota terpilih untuk nama file, misalnya `3507-3573`.
pub fn buku_daerah(kabkota: &str, periode: Option<Periode>, santri: &[SantriDaerah]) -> Buku {
    let rentang = periode.map_or_else(|| "semua".to_owned(), Periode::label);
    Buku {
        nama_file: format!("laporan-daerah-{kabkota}-{rentang}.xlsx"),
        lembar: vec![Lembar {
            nama: "Laporan Daerah",
            kolom: KOLOM.to_vec(),
            baris: santri.iter().map(baris).collect(),
        }],
    }
}

fn baris(santri: &SantriDaerah) -> Vec<Sel> {
    vec![
        Sel::teks_atau_kosong(santri.nomor_santri.clone()),
        Sel::teks(santri.nama.clone()),
        Sel::teks(label_jenis_kelamin(santri.jenis_kelamin)),
        santri.tanggal_lahir.map_or(Sel::Kosong, Sel::Tanggal),
        Sel::teks(santri.alamat.lengkap()),
        Sel::teks_atau_kosong(santri.no_hp.clone()),
        Sel::teks_atau_kosong(santri.email.clone()),
        Sel::waktu_atau_kosong(santri.masuk_terakhir),
        Sel::waktu_atau_kosong(santri.keluar_terakhir),
        Sel::teks(label_status(santri.status())),
    ]
}

#[cfg(test)]
#[path = "daerah_tests.rs"]
mod tests;
