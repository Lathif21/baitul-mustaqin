use laravel::db::AnyTransaction;

/// Impor ulang mencari santri dengan nomor lama yang sama (IMP-07, D-71); santri tanpa nomor lama
/// tidak pernah dicari lewat indeks ini.
const SQL: &str = "CREATE INDEX santri_nomor_lama_index ON santri (btrim(nomor_lama))
        WHERE nomor_lama IS NOT NULL AND deleted_at IS NULL";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).statement().await?;
    Ok(())
}
