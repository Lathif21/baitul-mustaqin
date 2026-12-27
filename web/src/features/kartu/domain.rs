//! Kartu santri (KRT-01, D-23, D-24): isi kartu dan syarat cetak. Tata letaknya satu template di
//! tampilan agar mudah diganti saat desain final datang (KRT-02).

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::santri::domain::JenisKelamin;

/// Domisili terkini santri dengan nama wilayah, untuk dicetak per baris.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct AlamatKartu {
    pub detail: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub desa: Option<String>,
    pub kecamatan: Option<String>,
    pub kabkota: Option<String>,
    pub provinsi: Option<String>,
}

impl AlamatKartu {
    /// Alamat per wilayah, dari alamat detail sampai provinsi; baris tanpa isi disembunyikan.
    pub fn baris(&self) -> Vec<String> {
        let rt_rw = (self.rt.is_some() || self.rw.is_some()).then(|| {
            let isi = |bagian: &Option<String>| bagian.clone().unwrap_or_else(|| "-".to_owned());
            format!("RT {}/RW {}", isi(&self.rt), isi(&self.rw))
        });
        [
            self.detail.clone(),
            rt_rw,
            self.desa.as_ref().map(|desa| format!("Desa/Kel. {desa}")),
            self.kecamatan
                .as_ref()
                .map(|kecamatan| format!("Kec. {kecamatan}")),
            self.kabkota.clone(),
            self.provinsi.clone(),
        ]
        .into_iter()
        .flatten()
        .filter(|baris| !baris.trim().is_empty())
        .collect()
    }
}

/// Isi kartu satu santri: data D-23; QR dibuat dari nomor santri saja.
#[derive(Clone, PartialEq, Eq)]
pub struct IsiKartu {
    pub santri_id: String,
    pub nomor: Option<String>,
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<Tanggal>,
    pub pekerjaan: Option<String>,
    pub alamat: AlamatKartu,
    pub is_ada_foto: bool,
}

impl IsiKartu {
    /// Kosong bila kartu boleh dicetak (OP-05: foto wajib; tanpa nomor santri tidak ada QR).
    pub fn alasan_tidak_bisa_cetak(&self) -> Vec<AlasanTidakBisaCetak> {
        let alasan = [
            (
                self.nomor.is_none(),
                AlasanTidakBisaCetak::NomorSantriBelumAda,
            ),
            (!self.is_ada_foto, AlasanTidakBisaCetak::FotoBelumAda),
        ];
        alasan
            .into_iter()
            .filter_map(|(is_kurang, alasan)| is_kurang.then_some(alasan))
            .collect()
    }
}

/// Isi tidak ditampilkan di Debug: berisi nama dan alamat (PRIV-01).
impl std::fmt::Debug for IsiKartu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IsiKartu(..)")
    }
}

impl std::fmt::Debug for AlamatKartu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AlamatKartu(..)")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlasanTidakBisaCetak {
    NomorSantriBelumAda,
    FotoBelumAda,
}

impl KodeKesalahan for AlasanTidakBisaCetak {
    fn kode(&self) -> &'static str {
        match self {
            Self::NomorSantriBelumAda => "nomor_santri_belum_ada",
            Self::FotoBelumAda => "foto_belum_ada",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GagalKartu {
    /// Santri tidak ada, sudah dihapus, atau di luar cakupan (D-55).
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    #[error("kartu belum bisa dicetak")]
    TidakBisaCetak(Vec<AlasanTidakBisaCetak>),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalKartu {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::TidakBisaCetak(_) => "kartu_belum_bisa_dicetak",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

pub trait RepositoriKartu {
    /// Isi kartu santri yang belum dihapus dan termasuk cakupan, atau `None`.
    fn isi(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<IsiKartu>, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
