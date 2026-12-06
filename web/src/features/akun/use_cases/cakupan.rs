use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::{CakupanWilayah, Role};
use crate::features::dpd::domain::RepositoriDpd;

#[derive(Debug, thiserror::Error)]
pub enum GagalTentukanCakupan {
    /// Akun DPD yang DPD-nya hilang; foreign key mencegahnya, jadi ini tanda data rusak.
    #[error("DPD akun tidak ditemukan")]
    DpdTidakDitemukan,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalTentukanCakupan {
    fn kode(&self) -> &'static str {
        match self {
            Self::DpdTidakDitemukan => "dpd_akun_tidak_ditemukan",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Cakupan wilayah pengguna yang login: Admin semua, DPD kab/kota DPD-nya (AUTH-03, D-55).
pub struct TentukanCakupan<D> {
    dpd: D,
}

impl<D: RepositoriDpd> TentukanCakupan<D> {
    pub fn new(dpd: D) -> Self {
        Self { dpd }
    }

    pub async fn jalankan(&self, role: &Role) -> Result<CakupanWilayah, GagalTentukanCakupan> {
        match role {
            Role::Admin => Ok(CakupanWilayah::Semua),
            Role::Dpd { dpd_id } => {
                let dpd = self.dpd.temukan(dpd_id).await?;
                let dpd = dpd.ok_or(GagalTentukanCakupan::DpdTidakDitemukan)?;
                Ok(CakupanWilayah::Kabkota(dpd.kode_kabkota))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::dpd::domain::RepositoriDpd;
    use crate::features::dpd::memori::RepositoriDpdMemori;
    use crate::features::wilayah::domain::KodeWilayah;

    #[tokio::test]
    async fn auth_03_admin_mendapat_cakupan_semua_wilayah() {
        let dpd = RepositoriDpdMemori::default();

        let cakupan = TentukanCakupan::new(&dpd).jalankan(&Role::Admin).await;

        assert_eq!(cakupan.unwrap(), CakupanWilayah::Semua);
    }

    #[tokio::test]
    async fn auth_03_dpd_mendapat_cakupan_kabkota_dpd_nya() {
        let dpd = RepositoriDpdMemori::default();
        let kode = KodeWilayah::dari("3507").unwrap();
        let malang = (&dpd).buat(&kode, "DPD Kabupaten Malang").await.unwrap();
        let role = Role::Dpd { dpd_id: malang.id };

        let cakupan = TentukanCakupan::new(&dpd).jalankan(&role).await;

        assert_eq!(cakupan.unwrap(), CakupanWilayah::Kabkota(kode));
    }

    #[tokio::test]
    async fn auth_03_menolak_dpd_akun_yang_tidak_ada() {
        let dpd = RepositoriDpdMemori::default();
        let role = Role::Dpd {
            dpd_id: "tidak-ada".to_owned(),
        };

        let hasil = TentukanCakupan::new(&dpd).jalankan(&role).await;

        assert_eq!(hasil.unwrap_err().kode(), "dpd_akun_tidak_ditemukan");
    }
}
