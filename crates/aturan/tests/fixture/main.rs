//! Setiap kasus di `fixtures/aturan/` harus lolos (OFF-05). Satu adaptor per aturan menerjemahkan
//! input JSON ke crate dan hasilnya kembali ke JSON; aturan tanpa adaptor membuat tes gagal.
//! Ditandai `cfg(test)` agar pembantu tes boleh memakai `unwrap` seperti tes biasa (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

mod isi_qr;
mod jeda;
mod keluar_awal;
mod nilai;
mod saran_loker;
mod scan_masuk;
mod status_kedatangan;

type Adaptor = fn(&Value) -> Value;

const SEMUA_ATURAN: [&str; 6] = [
    "jeda",
    "keluar_awal",
    "status_kedatangan",
    "scan_masuk",
    "saran_loker",
    "isi_qr",
];

fn adaptor_untuk(aturan: &str) -> Option<Adaptor> {
    match aturan {
        "jeda" => Some(jeda::jalankan),
        "keluar_awal" => Some(keluar_awal::jalankan),
        "status_kedatangan" => Some(status_kedatangan::jalankan),
        "scan_masuk" => Some(scan_masuk::jalankan),
        "saran_loker" => Some(saran_loker::jalankan),
        "isi_qr" => Some(isi_qr::jalankan),
        _ => None,
    }
}

#[test]
fn setiap_kasus_fixture_lolos() {
    let gagal: Vec<String> = berkas_fixture()
        .iter()
        .flat_map(|berkas| periksa_berkas(berkas))
        .collect();
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}

#[test]
fn setiap_aturan_bersama_punya_fixture() {
    let ada: Vec<String> = berkas_fixture()
        .iter()
        .map(|berkas| baca(berkas)["aturan"].to_string())
        .collect();
    for aturan in SEMUA_ATURAN {
        assert!(
            ada.contains(&format!("\"{aturan}\"")),
            "fixture `{aturan}` belum ada"
        );
    }
}

fn berkas_fixture() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/aturan");
    let mut berkas: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|isi| isi.unwrap().path())
        .filter(|jalur| jalur.extension().is_some_and(|ekstensi| ekstensi == "json"))
        .collect();
    berkas.sort();
    berkas
}

fn baca(berkas: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(berkas).unwrap()).unwrap()
}

fn periksa_berkas(berkas: &Path) -> Vec<String> {
    let isi = baca(berkas);
    let aturan = isi["aturan"].as_str().unwrap_or_default();
    let Some(adaptor) = adaptor_untuk(aturan) else {
        return vec![format!(
            "{}: aturan `{aturan}` tanpa adaptor",
            berkas.display()
        )];
    };
    let kasus = isi["kasus"].as_array().cloned().unwrap_or_default();
    kasus
        .iter()
        .filter_map(|satu| periksa_kasus(aturan, adaptor, satu))
        .collect()
}

fn periksa_kasus(aturan: &str, adaptor: Adaptor, kasus: &Value) -> Option<String> {
    let hasil = adaptor(&kasus["input"]);
    (hasil != kasus["hasil"]).then(|| {
        format!(
            "{aturan} / {}: diharapkan {}, didapat {hasil}",
            kasus["nama"], kasus["hasil"]
        )
    })
}
