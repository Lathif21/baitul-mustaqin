use aturan::isi_qr::{IsiQr, bedakan_isi_qr};
use serde_json::{Value, json};

use crate::nilai::teks;

pub fn jalankan(input: &Value) -> Value {
    match bedakan_isi_qr(teks(&input["isi"])) {
        IsiQr::KartuSantri(nomor) => json!({ "jenis": "kartu_santri", "nomor_santri": nomor }),
        IsiQr::TandaTerima(kode) => json!({ "jenis": "tanda_terima", "kode": kode }),
        IsiQr::TidakDikenal => json!({ "jenis": "tidak_dikenal" }),
    }
}
