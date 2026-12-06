use laravel::db::AnyTransaction;

/// btree_gist dibutuhkan exclusion constraint kedatangan yang tidak boleh tumpang tindih
/// (03-data-model.md). Ekstensi ini "trusted", jadi pemilik database boleh memasangnya.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE EXTENSION IF NOT EXISTS btree_gist").statement().await?;
    Ok(())
}
