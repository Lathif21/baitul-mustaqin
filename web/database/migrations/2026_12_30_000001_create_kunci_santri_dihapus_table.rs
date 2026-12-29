use laravel::db::AnyTransaction;

/// Sidik kunci impor santri yang data pribadinya dihapus (D-103): HMAC-SHA256 berkunci kunci
/// aplikasi, tanpa ID santri, agar impor ulang tidak membuat santri itu kembali.
const SQL: &str = "CREATE TABLE kunci_santri_dihapus (
            sidik bytea PRIMARY KEY,
            created_at timestamptz NOT NULL DEFAULT now(),
            CONSTRAINT kunci_santri_dihapus_sha256 CHECK (octet_length(sidik) = 32)
        )";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
