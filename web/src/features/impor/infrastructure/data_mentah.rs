//! Isi kolom `impor_baris`: data apa adanya dari file, ditambah hasil normalisasi (IMP-02).
//! Dihapus saat batch selesai (PRIV-05).

use serde_json::{Value, json};

use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::impor::domain::{
    BarisLama, BarisNormal, BarisTerbaca, HasilBaris, TanggalLahirLama,
};
use crate::features::santri::domain::JenisKelamin;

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

/// Isi `data_mentah` yang dibaca kembali saat baris disimpan menjadi santri (IMP-04).
#[derive(serde::Deserialize)]
struct IsiTersimpan {
    nomor_lama: Option<String>,
    nama: String,
    jenis_kelamin: Option<String>,
    tempat_lahir: Option<String>,
    tanggal_lahir: Option<String>,
    kabkota: Option<String>,
    tanggal_masuk: Option<String>,
    jumlah_kedatangan: Option<u32>,
    jenis_identitas: Option<String>,
    nomor_identitas: Option<String>,
    normal: NormalTersimpan,
}

#[derive(serde::Deserialize)]
struct NormalTersimpan {
    jenis_kelamin: String,
    tanggal_lahir: Option<String>,
    tahun_lahir: Option<i32>,
    kabkota_kunci: Option<String>,
}

/// Galat serde bisa mengutip isi sel, jadi diganti pesan tanpa data (PRIV-01).
pub(super) fn baca_normal(data_mentah: Value) -> laravel::Result<BarisNormal> {
    let isi: IsiTersimpan = serde_json::from_value(data_mentah)
        .map_err(|_| laravel::Error::msg("data_mentah baris impor tidak terbaca"))?;
    let normal = &isi.normal;
    let jenis_kelamin = JenisKelamin::dari_kode(&normal.jenis_kelamin)
        .ok_or_else(|| laravel::Error::msg("jenis kelamin tersimpan tidak dikenal"))?;
    let tanggal_lahir = match (normal.tanggal_lahir.as_deref(), normal.tahun_lahir) {
        (Some(iso), _) => TanggalLahirLama::Lengkap(dari_iso(iso)?),
        (None, Some(tahun)) => TanggalLahirLama::HanyaTahun(tahun),
        (None, None) => TanggalLahirLama::TidakTerbaca,
    };
    Ok(BarisNormal {
        jenis_kelamin,
        tanggal_lahir,
        kabkota_kunci: normal.kabkota_kunci.clone(),
        lama: baris_lama(isi)?,
    })
}

fn baris_lama(isi: IsiTersimpan) -> laravel::Result<BarisLama> {
    Ok(BarisLama {
        tanggal_masuk: isi.tanggal_masuk.as_deref().map(dari_iso).transpose()?,
        nomor_lama: isi.nomor_lama,
        nama: isi.nama,
        jenis_kelamin: isi.jenis_kelamin,
        tempat_lahir: isi.tempat_lahir,
        tanggal_lahir: isi.tanggal_lahir,
        kabkota: isi.kabkota,
        jumlah_kedatangan: isi.jumlah_kedatangan,
        jenis_identitas: isi.jenis_identitas,
        nomor_identitas: isi.nomor_identitas,
    })
}

/// Kebalikan [`iso`]: `YYYY-MM-DD`.
fn dari_iso(teks: &str) -> laravel::Result<Tanggal> {
    let galat = || laravel::Error::msg("tanggal tersimpan tidak valid");
    let mut bagian = teks.split('-');
    let mut angka = || bagian.next().and_then(|isi| isi.parse::<i32>().ok());
    let (tahun, bulan, hari) = (angka(), angka(), angka());
    let (Some(tahun), Some(bulan), Some(hari)) = (tahun, bulan, hari) else {
        return Err(galat());
    };
    let (bulan, hari) = (u8::try_from(bulan)?, u8::try_from(hari)?);
    Tanggal::dari(tahun, bulan, hari).map_err(|_| galat())
}
