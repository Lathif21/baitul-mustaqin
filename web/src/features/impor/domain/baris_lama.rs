//! Membaca satu baris file data lama (IMP-01, D-64). Enam kolom depan urutannya tetap; empat
//! isian ekor (tanggal masuk, jumlah kedatangan, jenis dan nomor identitas) posisinya bergeser
//! antarbaris, jadi dikenali dari pola isinya. Normalisasi menyusul (IMP-02).

use crate::bersama::{KodeKesalahan, Tanggal};

/// Kolom depan: nomor lama, nama, jenis kelamin, tempat lahir, tanggal lahir, kab/kota.
const JUMLAH_KOLOM_DEPAN: usize = 6;

/// Tahun tanggal masuk paling awal yang masuk akal (IMP-02).
const TAHUN_MASUK_PALING_AWAL: i32 = 1980;

const JENIS_IDENTITAS: [&str; 9] = [
    "KTP",
    "NIK",
    "SIM",
    "KK",
    "PASPOR",
    "PASPORT",
    "PASSPORT",
    "KITAS",
    "KARTU PELAJAR",
];

/// Isi satu sel lembar kerja, sudah dibaca dari file oleh adaptor.
#[derive(Clone, Debug, PartialEq)]
pub enum Sel {
    Kosong,
    Teks(String),
    Angka(f64),
    Tanggal(Tanggal),
}

/// Satu baris data lama yang terbaca, belum dinormalisasi.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct BarisLama {
    pub nomor_lama: Option<String>,
    pub nama: String,
    pub jenis_kelamin: Option<String>,
    pub tempat_lahir: Option<String>,
    /// Teks apa adanya; sel tanggal ditulis `YYYY-MM-DD`.
    pub tanggal_lahir: Option<String>,
    pub kabkota: Option<String>,
    pub tanggal_masuk: Option<Tanggal>,
    pub jumlah_kedatangan: Option<u32>,
    pub jenis_identitas: Option<String>,
    pub nomor_identitas: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsianEkor {
    TanggalMasuk,
    JumlahKedatangan,
    JenisIdentitas,
    NomorIdentitas,
}

/// Alasan baris tidak terbaca; hanya kode, tanpa isi sel (PRIV-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlasanGagal {
    TanpaNama,
    IsianGanda(IsianEkor),
}

impl KodeKesalahan for AlasanGagal {
    fn kode(&self) -> &'static str {
        match self {
            Self::TanpaNama => "baris_tanpa_nama",
            Self::IsianGanda(IsianEkor::TanggalMasuk) => "isian_ganda_tanggal_masuk",
            Self::IsianGanda(IsianEkor::JumlahKedatangan) => "isian_ganda_jumlah_kedatangan",
            Self::IsianGanda(IsianEkor::JenisIdentitas) => "isian_ganda_jenis_identitas",
            Self::IsianGanda(IsianEkor::NomorIdentitas) => "isian_ganda_nomor_identitas",
        }
    }
}

/// `Ok(None)` untuk baris kosong, yang dilewati.
pub fn baca_baris(sel: &[Sel], hari_ini: Tanggal) -> Result<Option<BarisLama>, AlasanGagal> {
    if sel.iter().all(|satu| teks_sel(satu).is_none()) {
        return Ok(None);
    }
    let depan = |indeks: usize| sel.get(indeks).and_then(teks_sel);
    let mut lama = BarisLama {
        nomor_lama: depan(0),
        nama: depan(1).ok_or(AlasanGagal::TanpaNama)?,
        jenis_kelamin: depan(2),
        tempat_lahir: depan(3),
        tanggal_lahir: depan(4),
        kabkota: depan(5),
        ..BarisLama::default()
    };
    for satu in sel.iter().skip(JUMLAH_KOLOM_DEPAN) {
        isi_ekor(&mut lama, satu, hari_ini)?;
    }
    Ok(Some(lama))
}

fn isi_ekor(lama: &mut BarisLama, sel: &Sel, hari_ini: Tanggal) -> Result<(), AlasanGagal> {
    if let Some(tanggal) = tanggal_masuk(sel, hari_ini) {
        return isi_sekali(&mut lama.tanggal_masuk, tanggal, IsianEkor::TanggalMasuk);
    }
    let Some(teks) = teks_sel(sel) else {
        return Ok(());
    };
    let angka = teks.bytes().all(|b| b.is_ascii_digit());
    match (angka, teks.len()) {
        (true, 1..=3) => {
            let jumlah = teks.parse().unwrap_or_default();
            isi_sekali(
                &mut lama.jumlah_kedatangan,
                jumlah,
                IsianEkor::JumlahKedatangan,
            )
        }
        (true, 6..=20) => isi_sekali(&mut lama.nomor_identitas, teks, IsianEkor::NomorIdentitas),
        _ => isi_jenis_identitas(lama, &teks),
    }
}

/// Teks yang bukan pola isian ekor (misalnya alamat sisipan) diabaikan.
fn isi_jenis_identitas(lama: &mut BarisLama, teks: &str) -> Result<(), AlasanGagal> {
    let jenis = teks.to_uppercase();
    if !JENIS_IDENTITAS.contains(&jenis.as_str()) {
        return Ok(());
    }
    isi_sekali(&mut lama.jenis_identitas, jenis, IsianEkor::JenisIdentitas)
}

fn isi_sekali<T>(tempat: &mut Option<T>, nilai: T, isian: IsianEkor) -> Result<(), AlasanGagal> {
    if tempat.is_some() {
        return Err(AlasanGagal::IsianGanda(isian));
    }
    *tempat = Some(nilai);
    Ok(())
}

/// Sel tanggal, atau 8 angka `DDMMYYYY`/`YYYYMMDD`, dengan tahun 1980 sampai hari ini (IMP-02).
fn tanggal_masuk(sel: &Sel, hari_ini: Tanggal) -> Option<Tanggal> {
    let is_wajar =
        |tanggal: &Tanggal| tanggal.tahun() >= TAHUN_MASUK_PALING_AWAL && *tanggal <= hari_ini;
    match sel {
        Sel::Tanggal(tanggal) => Some(*tanggal).filter(is_wajar),
        Sel::Teks(_) | Sel::Angka(_) => {
            let teks = teks_sel(sel)?;
            tafsiran_delapan_angka(&teks)
                .into_iter()
                .flatten()
                .find(is_wajar)
        }
        Sel::Kosong => None,
    }
}

/// `DDMMYYYY` lalu `YYYYMMDD`; tafsiran yang bukan tanggal kalender menjadi `None`.
fn tafsiran_delapan_angka(teks: &str) -> [Option<Tanggal>; 2] {
    if teks.len() != 8 || !teks.bytes().all(|b| b.is_ascii_digit()) {
        return [None, None];
    }
    let bagian = |dari: usize, sampai: usize| teks[dari..sampai].parse::<u16>().ok();
    let tanggal = |tahun: Option<u16>, bulan: Option<u16>, hari: Option<u16>| {
        let bulan = u8::try_from(bulan?).ok()?;
        Tanggal::dari(i32::from(tahun?), bulan, u8::try_from(hari?).ok()?).ok()
    };
    [
        tanggal(bagian(4, 8), bagian(2, 4), bagian(0, 2)),
        tanggal(bagian(0, 4), bagian(4, 6), bagian(6, 8)),
    ]
}

/// Teks sel tanpa spasi berlebih; angka bulat ditulis tanpa desimal, sel tanggal `YYYY-MM-DD`.
fn teks_sel(sel: &Sel) -> Option<String> {
    let teks = match sel {
        Sel::Kosong => return None,
        Sel::Teks(teks) => teks.split_whitespace().collect::<Vec<_>>().join(" "),
        Sel::Angka(angka) if angka.fract() == 0.0 => format!("{angka:.0}"),
        Sel::Angka(angka) => angka.to_string(),
        Sel::Tanggal(tanggal) => format!(
            "{:04}-{:02}-{:02}",
            tanggal.tahun(),
            tanggal.bulan(),
            tanggal.hari()
        ),
    };
    (!teks.is_empty()).then_some(teks)
}

/// Isi tidak ditampilkan di Debug: berisi nama dan nomor identitas (PRIV-01).
impl std::fmt::Debug for BarisLama {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BarisLama(..)")
    }
}

#[cfg(test)]
#[path = "baris_lama_tests.rs"]
mod tests;
