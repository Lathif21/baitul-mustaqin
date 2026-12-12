use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::nik::domain::{
    BagianTidakCocok, Nik, NikBukanEnamBelasDigit, PembandingSebagian, PemilikNik,
    RepositoriPemilikNik,
};
use crate::features::wilayah::domain::{KodeWilayah, RepositoriWilayah};

/// NIK yang diketik beserta data santri pembandingnya; bagian tanggal lahir yang tidak diketahui
/// tidak dicek (NIK-03, D-74). `santri_id` diisi saat mengubah santri, agar NIK santri itu sendiri
/// tidak dianggap sudah dipakai.
pub struct IsianNik {
    pub nik: String,
    pub pembanding: PembandingSebagian,
    pub santri_id: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalValidasiNik {
    #[error(transparent)]
    BukanEnamBelasDigit(#[from] NikBukanEnamBelasDigit),
    #[error("NIK tidak cocok: {0:?}")]
    TidakCocok(Vec<BagianTidakCocok>),
    /// `santri_id` hanya terisi bila pengguna berhak melihat santri pemiliknya (NIK-02).
    #[error("NIK sudah dipakai santri lain")]
    SudahDipakai { santri_id: Option<String> },
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalValidasiNik {
    fn kode(&self) -> &'static str {
        match self {
            Self::BukanEnamBelasDigit(galat) => galat.kode(),
            Self::TidakCocok(_) => "nik_tidak_cocok",
            Self::SudahDipakai { .. } => "nik_sudah_dipakai",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Validasi NIK lokal (NIK-01) dan keunikan (NIK-02) sebelum santri disimpan. NIK yang lolos
/// berstatus `valid_lokal` (NIK-04).
pub struct ValidasiNik<W, P> {
    wilayah: W,
    pemilik: P,
}

impl<W: RepositoriWilayah, P: RepositoriPemilikNik> ValidasiNik<W, P> {
    pub fn new(wilayah: W, pemilik: P) -> Self {
        Self { wilayah, pemilik }
    }

    pub async fn jalankan(
        &self,
        isian: &IsianNik,
        cakupan: &CakupanWilayah,
    ) -> Result<Nik, GagalValidasiNik> {
        let nik = Nik::dari(&isian.nik)?;
        let bagian = self.bagian_tidak_cocok(&nik, &isian.pembanding).await?;
        if !bagian.is_empty() {
            return Err(GagalValidasiNik::TidakCocok(bagian));
        }
        let pemilik = self.pemilik.cari(&nik).await?;
        tolak_bila_milik_santri_lain(pemilik, isian, cakupan)?;
        Ok(nik)
    }

    async fn bagian_tidak_cocok(
        &self,
        nik: &Nik,
        pembanding: &PembandingSebagian,
    ) -> Result<Vec<BagianTidakCocok>, GalatPenyimpanan> {
        let mut bagian = Vec::new();
        if !self.is_kecamatan_ada(nik.kode_kecamatan()).await? {
            bagian.push(BagianTidakCocok::Kecamatan);
        }
        bagian.extend(nik.bagian_tidak_cocok_sebagian(pembanding));
        Ok(bagian)
    }

    async fn is_kecamatan_ada(&self, kode: &KodeWilayah) -> Result<bool, GalatPenyimpanan> {
        Ok(self.wilayah.temukan(kode).await?.is_some())
    }
}

fn tolak_bila_milik_santri_lain(
    pemilik: Option<PemilikNik>,
    isian: &IsianNik,
    cakupan: &CakupanWilayah,
) -> Result<(), GagalValidasiNik> {
    let Some(pemilik) = pemilik else {
        return Ok(());
    };
    if isian.santri_id.as_deref() == Some(pemilik.santri_id.as_str()) {
        return Ok(());
    }
    let santri_id = cakupan
        .is_mencakup(&pemilik.kode_kabkota)
        .then_some(pemilik.santri_id);
    Err(GagalValidasiNik::SudahDipakai { santri_id })
}

#[cfg(test)]
#[path = "validasi_nik_tests.rs"]
mod tests;
