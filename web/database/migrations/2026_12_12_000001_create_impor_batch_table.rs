use laravel::db::AnyTransaction;

/// Batch impor data lama (IMP-01, IMP-07, D-37, D-64). File unggahan berisi data pribadi:
/// `file_path` dikosongkan setelah file dibaca dan dihapus (PRIV-05).
const SQL: &str = "CREATE TABLE impor_batch (
            id uuid PRIMARY KEY,
            nama_file text NOT NULL,
            oleh uuid NOT NULL REFERENCES pengguna (id),
            status text NOT NULL DEFAULT 'diproses',
            file_path text NULL,
            jumlah_baris integer NULL,
            baris_dibaca integer NOT NULL DEFAULT 0,
            alasan_gagal text NULL,
            jumlah_baru integer NOT NULL DEFAULT 0,
            jumlah_diperbarui integer NOT NULL DEFAULT 0,
            jumlah_gagal integer NOT NULL DEFAULT 0,
            jumlah_perlu_cek integer NOT NULL DEFAULT 0,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT impor_batch_status CHECK (
                status IN ('diproses', 'perlu_tinjau', 'selesai', 'gagal')
            ),
            CONSTRAINT impor_batch_kemajuan CHECK (
                baris_dibaca >= 0 AND (jumlah_baris IS NULL OR jumlah_baris >= 0)
            ),
            CONSTRAINT impor_batch_alasan_gagal
                CHECK ((status = 'gagal') = (alasan_gagal IS NOT NULL))
        );
        CREATE INDEX impor_batch_created_at_index ON impor_batch (created_at)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
