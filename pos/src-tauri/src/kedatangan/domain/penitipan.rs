//! Isian penitipan (TTP-01, D-79, D-80) dan kode tanda terima buatan perangkat (TTP-02).

use serde::Deserialize;

use super::{JenisBarang, LokerLokal, PenolakanMasuk};

/// Keterangan barang paling panjang 500 karakter setelah spasi di tepi dibuang (D-80).
pub const PANJANG_KETERANGAN_MAKS: usize = 500;

/// Huruf besar dan angka tanpa yang mudah tertukar (0/O, 1/I/L), agar kode mudah dibaca.
const HURUF_KODE: &[u8; 31] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";
const PANJANG_KODE: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BarangDititipkan {
    pub jenis_barang_id: String,
    pub jumlah: u32,
    pub keterangan: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PermintaanPenitipan {
    pub loker_id: String,
    pub barang: Vec<BarangDititipkan>,
}

/// Memeriksa loker dan barang terhadap daftar sejenis santri, lalu merapikan keterangan.
pub fn periksa_penitipan(
    permintaan: &PermintaanPenitipan,
    loker: &[LokerLokal],
    jenis_barang: &[JenisBarang],
) -> Result<Vec<BarangDititipkan>, PenolakanMasuk> {
    if !loker.iter().any(|satu| satu.id == permintaan.loker_id) {
        return Err(PenolakanMasuk::LokerTidakSesuai);
    }
    if permintaan.barang.is_empty() {
        return Err(PenolakanMasuk::BarangKosong);
    }
    permintaan
        .barang
        .iter()
        .map(|barang| periksa_barang(barang, jenis_barang))
        .collect()
}

fn periksa_barang(
    barang: &BarangDititipkan,
    jenis_barang: &[JenisBarang],
) -> Result<BarangDititipkan, PenolakanMasuk> {
    if !jenis_barang
        .iter()
        .any(|jenis| jenis.id == barang.jenis_barang_id)
    {
        return Err(PenolakanMasuk::JenisBarangTidakDitemukan);
    }
    if barang.jumlah == 0 {
        return Err(PenolakanMasuk::JumlahTidakSah);
    }
    Ok(BarangDititipkan {
        keterangan: rapikan_keterangan(barang.keterangan.as_deref())?,
        ..barang.clone()
    })
}

/// Spasi di tepi dibuang; keterangan kosong berarti tanpa keterangan (D-80).
fn rapikan_keterangan(keterangan: Option<&str>) -> Result<Option<String>, PenolakanMasuk> {
    let keterangan = keterangan.map(str::trim).filter(|isi| !isi.is_empty());
    if keterangan.is_some_and(|isi| isi.chars().count() > PANJANG_KETERANGAN_MAKS) {
        return Err(PenolakanMasuk::KeteranganTerlaluPanjang);
    }
    Ok(keterangan.map(str::to_owned))
}

/// `TT-` + 8 huruf dari bilangan acak; dipakai dengan bit acak UUIDv7 di infrastruktur.
pub fn kode_tanda_terima(mut acak: u64) -> String {
    let mut kode = String::from("TT-");
    for _ in 0..PANJANG_KODE {
        let indeks = usize::try_from(acak % HURUF_KODE.len() as u64).unwrap_or(0);
        kode.push(char::from(HURUF_KODE[indeks]));
        acak /= HURUF_KODE.len() as u64;
    }
    kode
}
