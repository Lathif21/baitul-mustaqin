use laravel::db::AnyTransaction;

/// Perangkat pos terdaftar dan token sinkronnya (AUTH-05, D-76). Hanya hash SHA-256 token yang
/// disimpan; token asli ditampilkan sekali kepada Admin. Token yang dicabut ditolak API pos sampai
/// Admin membuat token baru. `aktif` disiapkan model data, belum dipakai. `log_aktivitas` kini
/// mendapat foreign key ke perangkat yang dijanjikan migrasinya.
const SQL: &str = "CREATE TABLE perangkat (
            id uuid PRIMARY KEY,
            nama text NOT NULL,
            aktif boolean NOT NULL DEFAULT true,
            terakhir_sinkron_at timestamptz NULL,
            token_hash text NOT NULL,
            token_dicabut_at timestamptz NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT perangkat_nama_terisi CHECK (btrim(nama) <> ''),
            CONSTRAINT perangkat_token_hash_unik UNIQUE (token_hash)
        );
        ALTER TABLE log_aktivitas
            ADD CONSTRAINT log_aktivitas_perangkat_id_foreign
            FOREIGN KEY (perangkat_id) REFERENCES perangkat (id)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
