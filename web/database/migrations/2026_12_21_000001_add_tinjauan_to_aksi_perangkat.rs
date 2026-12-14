use laravel::db::AnyTransaction;

/// Tinjauan aksi pos yang ditolak (OFF-02, D-83): siapa, kapan, dan catatan wajibnya. Ketiganya
/// terisi tepat saat status `ditinjau`; catatan tidak kosong dan paling panjang 500 karakter.
const SQL: &str = "ALTER TABLE aksi_perangkat
            ADD COLUMN ditinjau_oleh uuid NULL REFERENCES pengguna (id),
            ADD COLUMN ditinjau_at timestamptz NULL,
            ADD COLUMN catatan_tinjau text NULL,
            ADD CONSTRAINT aksi_perangkat_tinjauan_lengkap CHECK (
                (status = 'ditinjau' AND ditinjau_oleh IS NOT NULL AND ditinjau_at IS NOT NULL
                    AND catatan_tinjau IS NOT NULL)
                OR (status <> 'ditinjau' AND ditinjau_oleh IS NULL AND ditinjau_at IS NULL
                    AND catatan_tinjau IS NULL)),
            ADD CONSTRAINT aksi_perangkat_catatan_tinjau CHECK (
                catatan_tinjau IS NULL
                OR (btrim(catatan_tinjau) <> '' AND char_length(catatan_tinjau) <= 500))";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
