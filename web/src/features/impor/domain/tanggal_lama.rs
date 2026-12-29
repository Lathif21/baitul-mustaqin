//! Tanggal di data lama (IMP-02): `DDMMYYYY` dicoba lebih dulu, lalu `YYYYMMDD`.

use crate::bersama::Tanggal;

const PEMISAH: [char; 3] = ['-', '/', '.'];

/// Tafsiran teks sebagai tanggal, urut prioritas; yang bukan tanggal kalender menjadi `None`.
/// Teks berpemisah `-`, `/`, atau `.` punya satu tafsiran: tahun 4 digit di depan atau belakang.
pub(super) fn tafsiran_tanggal(teks: &str) -> [Option<Tanggal>; 2] {
    if teks.contains(PEMISAH) {
        return [tafsiran_berpemisah(teks), None];
    }
    tafsiran_delapan_angka(teks)
}

pub(super) fn tafsiran_delapan_angka(teks: &str) -> [Option<Tanggal>; 2] {
    if teks.len() != 8 || !is_angka(teks) {
        return [None, None];
    }
    [
        tanggal(&teks[4..8], &teks[2..4], &teks[0..2]),
        tanggal(&teks[0..4], &teks[4..6], &teks[6..8]),
    ]
}

/// Hari dan bulan 1–2 digit, tahun 4 digit; tahun 2 digit tidak diterima.
fn tafsiran_berpemisah(teks: &str) -> Option<Tanggal> {
    let bagian: Vec<&str> = teks.split(PEMISAH).collect();
    let [depan, tengah, belakang] = bagian.as_slice() else {
        return None;
    };
    if !(1..=2).contains(&tengah.len()) {
        return None;
    }
    match (depan.len(), belakang.len()) {
        (4, 1..=2) => tanggal(depan, tengah, belakang),
        (1..=2, 4) => tanggal(belakang, tengah, depan),
        _ => None,
    }
}

fn tanggal(tahun: &str, bulan: &str, hari: &str) -> Option<Tanggal> {
    if ![tahun, bulan, hari].into_iter().all(is_angka) {
        return None;
    }
    Tanggal::dari(tahun.parse().ok()?, bulan.parse().ok()?, hari.parse().ok()?).ok()
}

fn is_angka(teks: &str) -> bool {
    !teks.is_empty() && teks.bytes().all(|b| b.is_ascii_digit())
}
