use laravel::db::AnyTransaction;

/// Kejadian penitipan (TTP-04, D-31, D-85): barang hilang, rusak, atau tidak sesuai, dengan
/// keterangan wajib. ID UUID agar nanti bisa dibuat aplikasi pos. Permanen (D-35).
const SQL: &str = "CREATE TABLE kejadian_penitipan (
            id uuid PRIMARY KEY,
            penitipan_id uuid NOT NULL REFERENCES penitipan (id),
            jenis text NOT NULL,
            keterangan text NOT NULL,
            dicatat_oleh uuid NOT NULL REFERENCES pengguna (id),
            dicatat_at timestamptz NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT kejadian_penitipan_jenis CHECK (
                jenis IN ('hilang', 'rusak', 'tidak_sesuai')
            ),
            CONSTRAINT kejadian_penitipan_keterangan CHECK (
                btrim(keterangan) <> '' AND char_length(keterangan) <= 500
            )
        );
        CREATE INDEX kejadian_penitipan_penitipan_index
            ON kejadian_penitipan (penitipan_id, dicatat_at)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
