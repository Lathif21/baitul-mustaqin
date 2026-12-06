use laravel::db::AnyTransaction;

/// DPD, satu per kab/kota (WIL-03, D-16). Kolom `tingkat` selalu 'kabkota' dan menjadi bagian
/// foreign key komposit ke wilayah(kode, tingkat), sehingga database sendiri menjamin kode DPD
/// adalah kab/kota.
const SQL: &str = "CREATE TABLE dpd (
            id uuid PRIMARY KEY,
            kode_kabkota text NOT NULL UNIQUE,
            tingkat text NOT NULL DEFAULT 'kabkota',
            nama text NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT dpd_tingkat_kabkota CHECK (tingkat = 'kabkota'),
            CONSTRAINT dpd_kabkota_foreign FOREIGN KEY (kode_kabkota, tingkat)
                REFERENCES wilayah (kode, tingkat)
        )";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).statement()
    .await?;
    Ok(())
}
