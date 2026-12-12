//! Pencocokan teks kab/kota data lama ke kode Kemendagri (IMP-03, D-69). Hanya kecocokan pasti
//! yang diterapkan otomatis; sisanya diputuskan Admin, dibantu saran nama yang paling mirip.

use crate::features::wilayah::domain::{Kabkota, KodeWilayah};

const JUMLAH_SARAN: usize = 3;
const AWALAN_KABUPATEN: [&str; 2] = ["KAB", "KABUPATEN"];
const AWALAN_KOTA: [&str; 3] = ["KOTA", "KOTAMADYA", "KODYA"];
/// "Kota Administrasi Jakarta Selatan" ditulis di data lama cukup "Jakarta Selatan".
const KATA_ADMINISTRASI: [&str; 2] = ["ADMINISTRASI", "ADM"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Jenis {
    Kabupaten,
    Kota,
}

/// Nama kab/kota terurai: jenis dari awalannya (bila ada) dan nama dasarnya.
struct NamaTerurai {
    jenis: Option<Jenis>,
    dasar: String,
}

/// Kunci teks: huruf besar, tanda baca menjadi spasi, spasi dirapikan. Satu keputusan
/// pencocokan berlaku untuk semua teks dengan kunci yang sama.
pub fn kunci_kabkota(teks: &str) -> Option<String> {
    let kunci = teks
        .to_uppercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|kata| !kata.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    (!kunci.is_empty()).then_some(kunci)
}

/// Satu-satunya kandidat dengan nama dasar dan jenis yang sama. Tanpa awalan dan ada kabupaten
/// serta kota bernama sama, kabupaten yang dipilih.
pub fn cocokkan_pasti(kunci: &str, daftar: &[Kabkota]) -> Option<KodeWilayah> {
    let dicari = urai(kunci);
    let kandidat: Vec<(Option<Jenis>, &Kabkota)> = daftar
        .iter()
        .filter_map(|kabkota| {
            let nama = urai_nama(kabkota)?;
            let is_jenis_cocok = dicari.jenis.is_none_or(|jenis| nama.jenis == Some(jenis));
            (nama.dasar == dicari.dasar && is_jenis_cocok).then_some((nama.jenis, kabkota))
        })
        .collect();
    if let Some(kode) = satu_satunya(kandidat.iter().map(|(_, kabkota)| *kabkota)) {
        return Some(kode);
    }
    let kabupaten = kandidat
        .iter()
        .filter(|(jenis, _)| *jenis == Some(Jenis::Kabupaten));
    dicari
        .jenis
        .is_none()
        .then(|| satu_satunya(kabupaten.map(|(_, kabkota)| *kabkota)))
        .flatten()
}

/// Kab/kota dengan nama dasar paling mirip (jarak edit); jenis yang berbeda dari awalan yang
/// tertulis menambah jarak sedikit, agar jenis yang tertulis didahulukan.
pub fn saran_terdekat<'a>(kunci: &str, daftar: &'a [Kabkota]) -> Vec<&'a Kabkota> {
    let dicari = urai(kunci);
    let mut berjarak: Vec<(usize, &Kabkota)> = daftar
        .iter()
        .filter_map(|kabkota| {
            let nama = urai_nama(kabkota)?;
            let beda_jenis = dicari.jenis.is_some() && dicari.jenis != nama.jenis;
            let jarak = jarak_edit(&dicari.dasar, &nama.dasar) * 2 + usize::from(beda_jenis);
            Some((jarak, kabkota))
        })
        .collect();
    berjarak.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.nama.cmp(&b.1.nama)));
    berjarak
        .into_iter()
        .take(JUMLAH_SARAN)
        .map(|(_, kabkota)| kabkota)
        .collect()
}

fn urai(kunci: &str) -> NamaTerurai {
    let mut kata: Vec<&str> = kunci.split(' ').collect();
    let jenis = match kata.first() {
        Some(awal) if AWALAN_KABUPATEN.contains(awal) => Some(Jenis::Kabupaten),
        Some(awal) if AWALAN_KOTA.contains(awal) => Some(Jenis::Kota),
        Some(_) | None => None,
    };
    if jenis.is_some() {
        kata.remove(0);
    }
    kata.retain(|satu| !KATA_ADMINISTRASI.contains(satu));
    NamaTerurai {
        jenis,
        dasar: kata.join(" "),
    }
}

fn urai_nama(kabkota: &Kabkota) -> Option<NamaTerurai> {
    kunci_kabkota(&kabkota.nama).map(|kunci| urai(&kunci))
}

fn satu_satunya<'a>(mut kandidat: impl Iterator<Item = &'a Kabkota>) -> Option<KodeWilayah> {
    let pertama = kandidat.next()?;
    kandidat.next().is_none().then(|| pertama.kode.clone())
}

/// Jarak Levenshtein per huruf.
fn jarak_edit(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut baris: Vec<usize> = (0..=b.len()).collect();
    for (i, huruf_a) in a.chars().enumerate() {
        let mut diagonal = i;
        baris[0] = i + 1;
        for (j, huruf_b) in b.iter().enumerate() {
            let atas = baris[j + 1];
            let ganti = diagonal + usize::from(huruf_a != *huruf_b);
            baris[j + 1] = (atas + 1).min(baris[j] + 1).min(ganti);
            diagonal = atas;
        }
    }
    baris[b.len()]
}

#[cfg(test)]
#[path = "kabkota_tests.rs"]
mod tests;
