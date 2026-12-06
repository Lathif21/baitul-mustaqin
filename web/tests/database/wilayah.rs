use app::features::wilayah::infrastructure::{
    DATA_KEPMENDAGRI_2025, RepositoriWilayahDatabase, baca_csv,
};
use app::features::wilayah::use_cases::{BarisWilayah, GagalMuatWilayah, MuatWilayah};
use laravel::db;
use laravel::testing::prelude::*;

async fn muat(baris: &[(&str, &str)]) -> Result<usize, GagalMuatWilayah> {
    let baris = baris.iter().map(|(kode, nama)| BarisWilayah {
        kode: (*kode).to_owned(),
        nama: (*nama).to_owned(),
    });
    MuatWilayah::new(RepositoriWilayahDatabase)
        .jalankan(baris)
        .await
}

async fn kolom(kode: &str, nama_kolom: &str) -> laravel::Result<Option<String>> {
    let baris = db::query!("SELECT * FROM wilayah WHERE kode = {kode}")
        .select_one()
        .await?;
    match baris {
        Some(baris) => baris.try_get::<Option<String>>(nama_kolom),
        None => Ok(None),
    }
}

async fn jumlah_wilayah() -> laravel::Result<i64> {
    let jumlah = db::query!("SELECT count(*) FROM wilayah")
        .scalar::<i64>()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn wil_01_memuat_wilayah_beserta_tingkat_dan_induknya(
    _app: Application,
) -> laravel::Result<()> {
    muat(&[
        ("35", "Jawa Timur"),
        ("3507", "Kabupaten Malang"),
        ("350701", "Donomulyo"),
        ("3507012001", "Tulungrejo"),
    ])
    .await?;

    assert_eq!(jumlah_wilayah().await?, 4);
    assert_eq!(
        kolom("3507012001", "tingkat").await?.as_deref(),
        Some("desa")
    );
    assert_eq!(
        kolom("3507012001", "kode_induk").await?.as_deref(),
        Some("350701")
    );
    assert_eq!(kolom("35", "kode_induk").await?, None);
    Ok(())
}

#[laravel::test]
async fn wil_01_memperbarui_nama_tanpa_menghapus_kode_lama(
    _app: Application,
) -> laravel::Result<()> {
    muat(&[
        ("35", "Jawa Timur"),
        ("3507", "Kab Malang"),
        ("350701", "Donomulyo"),
    ])
    .await?;

    muat(&[("35", "Jawa Timur"), ("3507", "Kabupaten Malang")]).await?;

    assert_eq!(
        kolom("3507", "nama").await?.as_deref(),
        Some("Kabupaten Malang")
    );
    assert_eq!(jumlah_wilayah().await?, 3);
    Ok(())
}

#[laravel::test]
async fn wil_01_menolak_muatan_yang_induknya_tidak_ada(_app: Application) -> laravel::Result<()> {
    let tanpa_induk = [
        ("35", "Jawa Timur"),
        ("3507", "Kabupaten Malang"),
        ("3601", "Yatim"),
    ];

    let hasil = muat(&tanpa_induk).await;

    assert!(matches!(hasil, Err(GagalMuatWilayah::Penyimpanan(_))));
    assert_eq!(jumlah_wilayah().await?, 0);
    Ok(())
}

#[laravel::test]
async fn wil_01_database_menolak_tingkat_yang_tidak_cocok_dengan_kode(_app: Application) {
    let hasil = db::query!(
        "INSERT INTO wilayah (kode, nama, tingkat, created_at, updated_at)
         VALUES ('35', 'Jawa Timur', 'kabkota', now(), now())"
    )
    .insert()
    .await;

    assert!(hasil.is_err_and(|galat| db::is_check_violation(&galat)));
}

#[laravel::test]
async fn wil_01_memuat_seluruh_data_kepmendagri_2025(_app: Application) -> laravel::Result<()> {
    let jumlah = MuatWilayah::new(RepositoriWilayahDatabase)
        .jalankan(baca_csv(DATA_KEPMENDAGRI_2025))
        .await?;

    let per_tingkat = db::query!(
        "SELECT tingkat || ':' || count(*) FROM wilayah GROUP BY tingkat ORDER BY tingkat"
    )
    .select_as::<String>()
    .await?;
    assert_eq!(jumlah, 91_599);
    assert_eq!(
        per_tingkat,
        ["desa:83762", "kabkota:514", "kecamatan:7285", "provinsi:38"]
    );
    Ok(())
}
