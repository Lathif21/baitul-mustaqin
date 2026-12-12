use aturan::jeda::periksa_jeda;
use serde_json::{Value, json};

use crate::nilai::{waktu, waktu_opsional};

pub fn jalankan(input: &Value) -> Value {
    let keluar = waktu_opsional(&input["waktu_keluar_terakhir"]);
    match periksa_jeda(keluar, waktu(&input["waktu_scan"])) {
        Ok(()) => json!({ "boleh": true }),
        Err(belum) => json!({
            "boleh": false,
            "kode": belum.kode(),
            "boleh_masuk": belum.boleh_masuk.to_string(),
        }),
    }
}
