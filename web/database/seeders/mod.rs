use laravel::db::seeder;

use crate::features::wilayah::infrastructure::{
    DATA_KEPMENDAGRI_2025, RepositoriWilayahDatabase, baca_csv,
};
use crate::features::wilayah::use_cases::MuatWilayah;

/// Seeder bawaan `db:seed`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    wilayah().await
}

/// Data wilayah Kemendagri; aman dijalankan ulang (WIL-01).
#[seeder]
pub async fn wilayah() -> laravel::Result<()> {
    let jumlah = MuatWilayah::new(RepositoriWilayahDatabase)
        .jalankan(baca_csv(DATA_KEPMENDAGRI_2025))
        .await?;
    tracing::info!(jumlah, "wilayah dimuat");
    Ok(())
}
