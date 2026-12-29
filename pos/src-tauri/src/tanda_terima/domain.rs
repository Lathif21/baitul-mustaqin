//! Isi tanda terima dan port printernya. Tata letak ESC/POS ada di `infrastructure` (rust.md,
//! Hardware).

use std::future::Future;

use jiff::Timestamp;

use crate::penyimpanan::infrastructure::GalatPenyimpanan;

#[derive(Clone, PartialEq, Eq)]
pub struct BarangTercetak {
    pub jenis: String,
    pub jumlah: u32,
    pub keterangan: Option<String>,
}

/// Penitipan aktif seorang santri, siap dicetak.
#[derive(Clone, PartialEq, Eq)]
pub struct DataTandaTerima {
    /// Lengkap dengan awalan `TT-`; isi QR persis kode ini.
    pub kode: String,
    pub nomor_santri: Option<String>,
    pub nama: String,
    pub loker_kode: String,
    pub barang: Vec<BarangTercetak>,
    pub dititipkan_at: Timestamp,
}

/// Isi tidak ditampilkan di Debug: berisi nama (PRIV-01).
impl std::fmt::Debug for DataTandaTerima {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataTandaTerima(..)")
    }
}

#[derive(Debug, thiserror::Error)]
#[error("printer struk tidak bisa dipakai: {0}")]
pub struct GalatPrinter(#[from] pub std::io::Error);

pub trait SumberTandaTerima {
    fn tanda_terima(
        &self,
        santri_id: &str,
    ) -> impl Future<Output = Result<Option<DataTandaTerima>, GalatPenyimpanan>> + Send;
}

pub trait PrinterStruk {
    fn cetak(
        &self,
        data: &DataTandaTerima,
    ) -> impl Future<Output = Result<(), GalatPrinter>> + Send;
}
