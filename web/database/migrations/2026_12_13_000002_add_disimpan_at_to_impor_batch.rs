use laravel::db::AnyTransaction;

/// Waktu Admin menekan "Simpan ke data santri" (IMP-04 s.d. IMP-06, D-70): mencegah batch
/// disimpan dua kali dan memberi tahu halaman bahwa job penyimpanan sedang berjalan.
const SQL: &str = "ALTER TABLE impor_batch ADD COLUMN disimpan_at timestamptz NULL";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).statement().await?;
    Ok(())
}
