//! Pembeda isi QR yang dipindai: kartu santri berisi nomor santri 13 digit (D-23), tanda terima
//! berisi `TT-<kode>` (TTP-02).

const PANJANG_NOMOR_SANTRI: usize = 13;
const AWALAN_TANDA_TERIMA: &str = "TT-";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsiQr<'a> {
    KartuSantri(&'a str),
    /// Kode tanpa awalan `TT-`.
    TandaTerima(&'a str),
    TidakDikenal,
}

/// Spasi dan akhir baris yang dikirim scanner diabaikan.
pub fn bedakan_isi_qr(isi: &str) -> IsiQr<'_> {
    let isi = isi.trim();
    if let Some(kode) = isi.strip_prefix(AWALAN_TANDA_TERIMA) {
        return if kode.is_empty() {
            IsiQr::TidakDikenal
        } else {
            IsiQr::TandaTerima(kode)
        };
    }
    let is_nomor_santri =
        isi.len() == PANJANG_NOMOR_SANTRI && isi.bytes().all(|huruf| huruf.is_ascii_digit());
    if is_nomor_santri {
        IsiQr::KartuSantri(isi)
    } else {
        IsiQr::TidakDikenal
    }
}
