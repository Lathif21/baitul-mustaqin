//! Saran loker saat penitipan (D-30, TTP-01).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisKelamin {
    L,
    P,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loker<'a> {
    pub kode: &'a str,
    pub jenis_kelamin: JenisKelamin,
    pub penitipan_aktif: u32,
}

/// Loker sejenis yang kosong; bila semua terisi, yang penitipan aktifnya paling sedikit. Seri
/// diputus oleh kode terkecil. Tanpa loker sejenis tidak ada saran.
pub fn saran_loker<'a>(jenis_kelamin: JenisKelamin, daftar: &[Loker<'a>]) -> Option<&'a str> {
    daftar
        .iter()
        .filter(|loker| loker.jenis_kelamin == jenis_kelamin)
        .min_by_key(|loker| (loker.penitipan_aktif, loker.kode))
        .map(|loker| loker.kode)
}
