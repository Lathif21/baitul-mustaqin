//! Domain NIK: validasi lokal (NIK-01), keunikan (NIK-02), dan status (NIK-04).

mod nik;

use std::future::Future;

use crate::bersama::GalatPenyimpanan;
use crate::features::wilayah::domain::KodeWilayah;

pub use nik::{
    BagianTidakCocok, DataPembanding, LahirDiketahui, Nik, NikBukanEnamBelasDigit,
    PembandingSebagian, StatusNik,
};

/// Santri yang sudah memakai sebuah NIK, dengan kab/kota domisili terkininya untuk cek cakupan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PemilikNik {
    pub santri_id: String,
    pub kode_kabkota: KodeWilayah,
}

/// Port pencari pemilik NIK (NIK-02). Adaptor database dibuat bersama tabel santri (SAN-01), yang
/// juga menjaga keunikan dengan indeks unik.
pub trait RepositoriPemilikNik {
    fn cari(
        &self,
        nik: &Nik,
    ) -> impl Future<Output = Result<Option<PemilikNik>, GalatPenyimpanan>> + Send;
}
