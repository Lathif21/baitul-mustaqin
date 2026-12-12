use aturan::scan_masuk::{KeadaanSantri, periksa_scan_masuk};
use serde_json::{Value, json};

use crate::nilai::{waktu, waktu_opsional};

pub fn jalankan(input: &Value) -> Value {
    let santri = KeadaanSantri {
        is_di_pondok: input["di_pondok"].as_bool().unwrap(),
        izin_aktif_kedaluwarsa_at: waktu_opsional(&input["izin_aktif_kedaluwarsa_at"]),
        keluar_terakhir: waktu_opsional(&input["waktu_keluar_terakhir"]),
        is_nik_valid: input["nik_valid"].as_bool().unwrap(),
    };
    match periksa_scan_masuk(&santri, waktu(&input["waktu_scan"])) {
        Ok(()) => json!({ "boleh": true }),
        Err(penolakan) => json!({ "boleh": false, "kode": penolakan.kode() }),
    }
}
