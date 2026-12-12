use aturan::loker::{JenisKelamin, Loker, saran_loker};
use serde_json::{Value, json};

use crate::nilai::teks;

pub fn jalankan(input: &Value) -> Value {
    let daftar = input["loker"].as_array().unwrap();
    let loker: Vec<Loker<'_>> = daftar.iter().map(loker_dari).collect();
    let saran = saran_loker(jenis_kelamin(&input["jenis_kelamin"]), &loker);
    json!({ "saran": saran })
}

fn loker_dari(nilai: &Value) -> Loker<'_> {
    Loker {
        kode: teks(&nilai["kode"]),
        jenis_kelamin: jenis_kelamin(&nilai["jenis_kelamin"]),
        penitipan_aktif: u32::try_from(nilai["penitipan_aktif"].as_u64().unwrap()).unwrap(),
    }
}

fn jenis_kelamin(nilai: &Value) -> JenisKelamin {
    match teks(nilai) {
        "L" => JenisKelamin::L,
        "P" => JenisKelamin::P,
        lain => panic!("jenis kelamin tidak dikenal: {lain}"),
    }
}
