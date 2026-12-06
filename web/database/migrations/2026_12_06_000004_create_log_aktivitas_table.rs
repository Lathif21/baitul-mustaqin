use laravel::db::AnyTransaction;

/// Log aktivitas (LOG-01 s.d. LOG-03), tanpa data pribadi. `waktu` adalah waktu kejadian (untuk
/// aksi pos offline: waktu di perangkat), `created_at` waktu entri diterima server. Entri tidak
/// pernah diubah, jadi tanpa `updated_at`. `perangkat_id` belum punya foreign key karena tabel
/// perangkat baru dibuat di AUTH-05; FK ditambahkan di migrasi itu.
const SQL: &str = "CREATE TABLE log_aktivitas (
            id uuid PRIMARY KEY,
            waktu timestamptz NOT NULL,
            pengguna_id uuid NULL REFERENCES pengguna (id),
            aksi text NOT NULL,
            entitas text NULL,
            entitas_id uuid NULL,
            alasan text NULL,
            sumber text NOT NULL,
            perangkat_id uuid NULL,
            created_at timestamptz NOT NULL,
            CONSTRAINT log_aktivitas_sumber CHECK (sumber IN ('web', 'pos')),
            CONSTRAINT log_aktivitas_entitas_lengkap
                CHECK ((entitas IS NULL) = (entitas_id IS NULL)),
            CONSTRAINT log_aktivitas_perangkat_hanya_pos
                CHECK (perangkat_id IS NULL OR sumber = 'pos')
        );
        CREATE INDEX log_aktivitas_waktu_index ON log_aktivitas (waktu);
        CREATE INDEX log_aktivitas_pengguna_waktu_index ON log_aktivitas (pengguna_id, waktu);
        CREATE INDEX log_aktivitas_aksi_waktu_index ON log_aktivitas (aksi, waktu);
        CREATE INDEX log_aktivitas_entitas_index ON log_aktivitas (entitas, entitas_id)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
