use aturan::kedatangan::is_keluar_sebelum_seminggu;
use serde_json::{Value, json};

use crate::nilai::waktu;

pub fn jalankan(input: &Value) -> Value {
    let masuk = waktu(&input["waktu_masuk"]);
    let keluar = waktu(&input["waktu_keluar"]);
    json!({ "sebelum_seminggu": is_keluar_sebelum_seminggu(masuk, keluar) })
}
