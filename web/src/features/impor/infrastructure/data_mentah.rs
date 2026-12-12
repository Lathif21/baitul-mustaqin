//! Isi kolom `impor_baris`: data apa adanya dari file, ditambah hasil normalisasi (IMP-02).
//! Dihapus saat batch selesai (PRIV-05).

use serde_json::{Value, json};

use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::impor::domain::{
    BarisLama, BarisNormal, BarisTerbaca, HasilBaris, TanggalLahirLama,
};

pub(super) fn json_baris(baris: &BarisTerbaca) -> Value {
    let (status, data_mentah, pesan) = match &baris.hasil {
        HasilBaris::Terbaca(normal) => ("terbaca", json_terbaca(normal), None),
        HasilBaris::Gagal(alasan) => ("gagal", Value::Null, Some(alasan.kode())),
    };
    json!({
        "id": laravel::str::uuid7().to_string(),
        "nomor_baris": baris.nomor_baris,
        "data_mentah": data_mentah,
        "status": status,
        "pesan": pesan,
    })
}

fn json_terbaca(normal: &BarisNormal) -> Value {
    let mut isi = json_lama(&normal.lama);
    isi["normal"] = json_normal(normal);
    isi
}

/// Tanggal lahir yang tidak lengkap kosong, dengan tahunnya bila tertulis (IMP-02, D-67).
fn json_normal(normal: &BarisNormal) -> Value {
    let (tanggal_lahir, tahun_lahir) = match normal.tanggal_lahir {
        TanggalLahirLama::Lengkap(tanggal) => (Some(iso(tanggal)), Some(tanggal.tahun())),
        TanggalLahirLama::HanyaTahun(tahun) => (None, Some(tahun)),
        TanggalLahirLama::TidakTerbaca => (None, None),
    };
    json!({
        "jenis_kelamin": normal.jenis_kelamin.kode(),
        "tanggal_lahir": tanggal_lahir,
        "tahun_lahir": tahun_lahir,
        "tanggal_lahir_perlu_dilengkapi": normal.tanggal_lahir.is_perlu_dilengkapi(),
        "kabkota_kunci": normal.kabkota_kunci,
    })
}

fn json_lama(lama: &BarisLama) -> Value {
    json!({
        "nomor_lama": lama.nomor_lama,
        "nama": lama.nama,
        "jenis_kelamin": lama.jenis_kelamin,
        "tempat_lahir": lama.tempat_lahir,
        "tanggal_lahir": lama.tanggal_lahir,
        "kabkota": lama.kabkota,
        "tanggal_masuk": lama.tanggal_masuk.map(iso),
        "jumlah_kedatangan": lama.jumlah_kedatangan,
        "jenis_identitas": lama.jenis_identitas,
        "nomor_identitas": lama.nomor_identitas,
    })
}

fn iso(tanggal: Tanggal) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        tanggal.tahun(),
        tanggal.bulan(),
        tanggal.hari()
    )
}
