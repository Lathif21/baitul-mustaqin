use laravel::db::AnyTransaction;

/// Baris file impor (IMP-01, D-64): `terbaca` menunggu normalisasi (IMP-02). `data_mentah` berisi
/// data pribadi dan dihapus saat batch selesai (PRIV-05).
const SQL: &str = "CREATE TABLE impor_baris (
            id uuid PRIMARY KEY,
            batch_id uuid NOT NULL REFERENCES impor_batch (id) ON DELETE CASCADE,
            nomor_baris integer NOT NULL,
            data_mentah jsonb NULL,
            status text NOT NULL,
            pesan text NULL,
            santri_id uuid NULL REFERENCES santri (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT impor_baris_status CHECK (
                status IN ('terbaca', 'baru', 'diperbarui', 'gagal', 'perlu_cek')
            ),
            CONSTRAINT impor_baris_nomor CHECK (nomor_baris >= 1),
            CONSTRAINT impor_baris_gagal_berpesan CHECK (status <> 'gagal' OR pesan IS NOT NULL)
        );
        CREATE UNIQUE INDEX impor_baris_batch_nomor_unique ON impor_baris (batch_id, nomor_baris);
        CREATE INDEX impor_baris_batch_status_index ON impor_baris (batch_id, status)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
