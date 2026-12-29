use laravel::db::AnyTransaction;

/// Alasan wajib saat scan keluar kurang dari 7 × 24 jam setelah masuk (OP-01, D-79). Disimpan
/// permanen bersama kedatangan (D-35), bukan hanya di log yang terhapus setelah 6 bulan.
const SQL: &str = "ALTER TABLE kedatangan ADD COLUMN alasan_keluar_awal text NULL;
        ALTER TABLE kedatangan ADD CONSTRAINT kedatangan_alasan_keluar_awal CHECK (
            alasan_keluar_awal IS NULL
            OR (waktu_keluar IS NOT NULL AND btrim(alasan_keluar_awal) <> '')
        )";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
