//! Laporan Pusat (LAP-01, D-13, D-88): rekap kedatangan per kab/kota domisili saat masuk dan daftar
//! kedatangan dalam periode. Satu kedatangan dihitung satu santri masuk.

use std::collections::BTreeMap;
use std::time::SystemTime;

use crate::features::kedatangan::domain::StatusKedatangan;
use crate::features::santri::domain::JenisKelamin;

use super::buku::{Buku, Lembar, Sel};
use super::periode::Periode;

/// Kedatangan yang masuk dalam periode, dengan urutannya: kedatangan sebelumnya ditambah urutan
/// di sistem (D-82).
#[derive(Clone, PartialEq, Eq)]
pub struct KedatanganPusat {
    pub nomor_santri: Option<String>,
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub nama_kabkota: String,
    pub nama_provinsi: String,
    pub waktu_masuk: SystemTime,
    pub waktu_keluar: Option<SystemTime>,
    pub nomor_kamar: String,
    /// Jumlah kedatangan sebelumnya; null = belum diisi.
    pub sebelumnya: Option<u32>,
    /// Kedatangan ke berapa di sistem untuk santri ini, mulai 1.
    pub ke_di_sistem: u32,
}

impl KedatanganPusat {
    pub fn status(&self) -> StatusKedatangan {
        let urutan = aturan::kedatangan::urutan_kedatangan(self.sebelumnya, self.ke_di_sistem);
        StatusKedatangan::dari_urutan(urutan)
    }
}

/// Isi tidak ditampilkan di Debug: berisi nama (PRIV-01).
impl std::fmt::Debug for KedatanganPusat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KedatanganPusat(..)")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Jumlah {
    masuk: u64,
    putra: u64,
    putri: u64,
    sering: u64,
}

impl Jumlah {
    fn tambah(&mut self, kedatangan: &KedatanganPusat) {
        self.masuk += 1;
        match kedatangan.jenis_kelamin {
            JenisKelamin::L => self.putra += 1,
            JenisKelamin::P => self.putri += 1,
        }
        self.sering += u64::from(kedatangan.status() == StatusKedatangan::Sering);
    }

    fn sel(self) -> [Sel; 4] {
        [self.masuk, self.putra, self.putri, self.sering].map(Sel::Angka)
    }
}

pub fn buku_pusat(periode: Periode, kedatangan: &[KedatanganPusat]) -> Buku {
    Buku {
        nama_file: format!("laporan-pusat-{}.xlsx", periode.label()),
        lembar: vec![rekap_wilayah(kedatangan), daftar_santri_masuk(kedatangan)],
    }
}

type Wilayah<'a> = (&'a str, &'a str);

/// Per (provinsi, kab/kota), terbanyak dulu; yang sama banyak urut nama.
fn jumlah_per_wilayah(kedatangan: &[KedatanganPusat]) -> Vec<(Wilayah<'_>, Jumlah)> {
    let mut per_wilayah: BTreeMap<Wilayah<'_>, Jumlah> = BTreeMap::new();
    for satu in kedatangan {
        let kunci = (satu.nama_provinsi.as_str(), satu.nama_kabkota.as_str());
        per_wilayah.entry(kunci).or_default().tambah(satu);
    }
    let mut urut: Vec<_> = per_wilayah.into_iter().collect();
    urut.sort_by_key(|(_, jumlah)| std::cmp::Reverse(jumlah.masuk));
    urut
}

fn rekap_wilayah(kedatangan: &[KedatanganPusat]) -> Lembar {
    let mut total = Jumlah::default();
    kedatangan.iter().for_each(|satu| total.tambah(satu));
    let urut = jumlah_per_wilayah(kedatangan);
    let mut baris: Vec<Vec<Sel>> = urut.into_iter().map(baris_rekap).collect();
    baris.push(baris_rekap((("Total", ""), total)));
    Lembar {
        nama: "Rekap Wilayah",
        kolom: vec![
            "Provinsi",
            "Kab/kota",
            "Santri masuk",
            "Putra",
            "Putri",
            "Sering",
        ],
        baris,
    }
}

fn baris_rekap(((provinsi, kabkota), jumlah): (Wilayah<'_>, Jumlah)) -> Vec<Sel> {
    let mut baris = vec![Sel::teks(provinsi), Sel::teks(kabkota)];
    baris.extend(jumlah.sel());
    baris
}

const KOLOM_DAFTAR: [&str; 9] = [
    "Nomor santri",
    "Nama",
    "Jenis kelamin",
    "Kab/kota",
    "Provinsi",
    "Waktu masuk",
    "Waktu keluar",
    "Kamar",
    "Status kedatangan",
];

fn daftar_santri_masuk(kedatangan: &[KedatanganPusat]) -> Lembar {
    let mut urut: Vec<&KedatanganPusat> = kedatangan.iter().collect();
    urut.sort_by_key(|satu| satu.waktu_masuk);
    Lembar {
        nama: "Daftar Santri Masuk",
        kolom: KOLOM_DAFTAR.to_vec(),
        baris: urut.into_iter().map(baris_daftar).collect(),
    }
}

fn baris_daftar(satu: &KedatanganPusat) -> Vec<Sel> {
    vec![
        Sel::teks_atau_kosong(satu.nomor_santri.clone()),
        Sel::teks(satu.nama.clone()),
        Sel::teks(label_jenis_kelamin(satu.jenis_kelamin)),
        Sel::teks(satu.nama_kabkota.clone()),
        Sel::teks(satu.nama_provinsi.clone()),
        Sel::Waktu(satu.waktu_masuk),
        Sel::waktu_atau_kosong(satu.waktu_keluar),
        Sel::teks(satu.nomor_kamar.clone()),
        Sel::teks(label_status(satu.status())),
    ]
}

pub fn label_jenis_kelamin(jenis_kelamin: JenisKelamin) -> &'static str {
    match jenis_kelamin {
        JenisKelamin::L => "Laki-laki",
        JenisKelamin::P => "Perempuan",
    }
}

/// Seperti di profil santri (D-82); "Belum ada kedatangan" untuk Laporan Daerah (LAP-02).
pub fn label_status(status: StatusKedatangan) -> String {
    match status {
        StatusKedatangan::BelumPernah => "Belum ada kedatangan".to_owned(),
        StatusKedatangan::Ke(urutan) => format!("Ke-{urutan}"),
        StatusKedatangan::Sering => "Sering".to_owned(),
    }
}

#[cfg(test)]
#[path = "pusat_tests.rs"]
mod tests;
