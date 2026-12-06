use laravel::db::AnyTransaction;

/// Pencarian sebagian nama dengan tanggal lahir (SAN-03, D-61) menyaring lewat `tanggal_lahir`;
/// indeks `(lower(nama), tanggal_lahir)` tidak terpakai untuk ILIKE dengan `%` di depan.
const SQL: &str = "CREATE INDEX santri_tanggal_lahir_index ON santri (tanggal_lahir)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).statement().await?;
    Ok(())
}
