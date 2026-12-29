use laravel::db;
use laravel::testing::prelude::*;

use app::bersama::{GalatPenyimpanan, Tanggal};
use app::features::akun::domain::CakupanWilayah;
use app::features::nik::domain::{
    BagianTidakCocok, DataPembanding, Nik, PemilikNik, RepositoriPemilikNik,
};
use app::features::nik::use_cases::{GagalValidasiNik, IsianNik, ValidasiNik};
use app::features::santri::domain::JenisKelamin;
use app::features::wilayah::infrastructure::RepositoriWilayahDatabase;

use crate::bantuan::siapkan_kabkota;

/// Tabel santri belum ada (dibuat di SAN-01): belum ada NIK yang terpakai.
struct BelumAdaPemilik;

impl RepositoriPemilikNik for BelumAdaPemilik {
    async fn cari(&self, _nik: &Nik) -> Result<Option<PemilikNik>, GalatPenyimpanan> {
        Ok(None)
    }
}

async fn siapkan_kecamatan() -> laravel::Result<()> {
    siapkan_kabkota().await?;
    db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, kode_induk, created_at, updated_at)
         VALUES ('350701', 'Donomulyo', 'kecamatan', '3507', now(), now())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn validasi(nik: &str) -> laravel::Result<Result<Nik, GagalValidasiNik>> {
    let isian = IsianNik {
        nik: nik.to_owned(),
        pembanding: DataPembanding {
            tanggal_lahir: Tanggal::dari(1999, 3, 12)?,
            jenis_kelamin: JenisKelamin::L,
        }
        .into(),
        santri_id: None,
    };
    let validasi = ValidasiNik::new(RepositoriWilayahDatabase, BelumAdaPemilik);
    Ok(validasi.jalankan(&isian, &CakupanWilayah::Semua).await)
}

#[laravel::test]
async fn nik_01_menerima_nik_dengan_kecamatan_yang_ada(_app: Application) -> laravel::Result<()> {
    siapkan_kecamatan().await?;

    let nik = validasi("3507011203990001").await?;

    assert!(nik.is_ok());
    Ok(())
}

#[laravel::test]
async fn nik_01_menolak_kecamatan_yang_tidak_ada_atau_bukan_kecamatan(
    _app: Application,
) -> laravel::Result<()> {
    siapkan_kecamatan().await?;

    for nik in ["3507021203990001", "3507001203990001"] {
        let Err(GagalValidasiNik::TidakCocok(bagian)) = validasi(nik).await? else {
            return Err(laravel::Error::msg(
                "kecamatan yang tidak ada harus ditolak",
            ));
        };
        assert_eq!(bagian, [BagianTidakCocok::Kecamatan]);
    }
    Ok(())
}
