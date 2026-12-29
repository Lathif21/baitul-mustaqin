use laravel::db::AnyTransaction;

/// Waktu data pribadi santri dihapus atas permintaan (D-101); membedakannya dari santri yang
/// digabung (D-72). Hanya terisi bersama `deleted_at`.
const SQL: &str = "ALTER TABLE santri ADD COLUMN data_pribadi_dihapus_at timestamptz NULL;
        ALTER TABLE santri ADD CONSTRAINT santri_data_pribadi_dihapus_lunak CHECK (
            data_pribadi_dihapus_at IS NULL OR deleted_at IS NOT NULL
        )";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
