//! Cakupan wilayah pengguna yang login, untuk handler yang membaca atau menulis data santri
//! (AUTH-03, PRIV-03, D-55). Handler meneruskannya ke use case; repositori memakainya di query.

use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::akun::use_cases::TentukanCakupan;
use crate::features::dpd::infrastructure::RepositoriDpdDatabase;

pub async fn cakupan_untuk(pengguna: &Pengguna) -> laravel::Result<CakupanWilayah> {
    let role = pengguna.role_domain()?;
    let cakupan = TentukanCakupan::new(RepositoriDpdDatabase)
        .jalankan(&role)
        .await?;
    Ok(cakupan)
}
