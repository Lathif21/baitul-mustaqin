//! Aksi jenis barang baru diteruskan ke fitur penitipan (TTP-01, D-78). Adaptor penitipan dan
//! log disuntikkan oleh pemanggil, sehingga sinkron hanya bergantung pada port dan use case-nya.

use crate::bersama::GalatPenyimpanan;
use crate::features::log::domain::PencatatAktivitas;
use crate::features::penitipan::domain::{GagalSatukanJenisBarang, RepositoriJenisBarangPerangkat};
use crate::features::penitipan::use_cases::SatukanJenisBarang;
use crate::features::sinkron::domain::{
    AksiPerangkat, HasilAksi, JenisBarangBaru, PenanganJenisBarang, Penolakan,
};

pub struct PenanganJenisBarangPenitipan<R, L> {
    pub jenis_barang: R,
    pub log: L,
}

impl<R, L> PenanganJenisBarang for PenanganJenisBarangPenitipan<R, L>
where
    R: RepositoriJenisBarangPerangkat + Copy + Send + Sync,
    L: PencatatAktivitas + Copy + Send + Sync,
{
    async fn satukan(
        &self,
        aksi: &AksiPerangkat,
        jenis: &JenisBarangBaru,
    ) -> Result<HasilAksi, GalatPenyimpanan> {
        let satukan = SatukanJenisBarang::new(self.jenis_barang, self.log, aksi.konteks());
        match satukan.jalankan(&jenis.jenis_barang_id, &jenis.nama).await {
            Ok(id) => Ok(HasilAksi::Diterima {
                jenis_barang_id: Some(id),
            }),
            Err(GagalSatukanJenisBarang::NamaKosong) => {
                Ok(HasilAksi::Ditolak(Penolakan::NamaJenisBarangKosong))
            }
            Err(GagalSatukanJenisBarang::Penyimpanan(galat)) => Err(galat),
        }
    }
}
