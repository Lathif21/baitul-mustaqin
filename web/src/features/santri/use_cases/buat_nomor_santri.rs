use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::santri::domain::{
    GagalAmbilUrutan, GagalSusunNomor, NomorSantri, RepositoriUrutanNomor, TanggalDaftar,
};
use crate::features::wilayah::domain::{KodeWilayah, Tingkat};

#[derive(Debug, thiserror::Error)]
pub enum GagalBuatNomor {
    #[error(transparent)]
    Susun(#[from] GagalSusunNomor),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalBuatNomor {
    fn kode(&self) -> &'static str {
        match self {
            Self::Susun(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalAmbilUrutan> for GagalBuatNomor {
    fn from(galat: GagalAmbilUrutan) -> Self {
        match galat {
            GagalAmbilUrutan::Habis => Self::Susun(GagalSusunNomor::UrutanHabis),
            GagalAmbilUrutan::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Membuat nomor santri baru (SAN-02). Dipanggil di dalam transaksi penyimpanan santri, sehingga
/// urutan ikut batal bila santri gagal disimpan. Pendaftaran baru memakai
/// [`TanggalDaftar::wib_pada`] waktu simpan; data lama memakai tanggal masuknya (IMP-04).
pub struct BuatNomorSantri<R> {
    urutan: R,
}

impl<R: RepositoriUrutanNomor> BuatNomorSantri<R> {
    pub fn new(urutan: R) -> Self {
        Self { urutan }
    }

    pub async fn jalankan(
        &self,
        tanggal: &TanggalDaftar,
        kode_dpd: &KodeWilayah,
    ) -> Result<NomorSantri, GagalBuatNomor> {
        // Diperiksa sebelum mengambil urutan, agar kode yang salah tidak memakai satu urutan.
        if kode_dpd.tingkat() != Tingkat::Kabkota {
            return Err(GagalSusunNomor::BukanKabkota.into());
        }
        let urutan = self.urutan.ambil_berikutnya(tanggal, kode_dpd).await?;
        Ok(NomorSantri::baru(tanggal, kode_dpd, urutan)?)
    }
}

#[cfg(test)]
#[path = "buat_nomor_santri_tests.rs"]
mod tests;
