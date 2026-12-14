use laravel::db::AnyTransaction;

/// Koreksi waktu kedatangan oleh Admin (KED-04, D-85): satu baris per kolom yang berubah, dengan
/// nilai lama dan baru serta alasan wajib. Permanen (D-35).
const SQL: &str = "CREATE TABLE koreksi_kedatangan (
            id uuid PRIMARY KEY,
            kedatangan_id uuid NOT NULL REFERENCES kedatangan (id),
            kolom text NOT NULL,
            nilai_lama timestamptz NOT NULL,
            nilai_baru timestamptz NOT NULL,
            alasan text NOT NULL,
            oleh uuid NOT NULL REFERENCES pengguna (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT koreksi_kedatangan_kolom CHECK (kolom IN ('waktu_masuk', 'waktu_keluar')),
            CONSTRAINT koreksi_kedatangan_berubah CHECK (nilai_baru <> nilai_lama),
            CONSTRAINT koreksi_kedatangan_alasan CHECK (
                btrim(alasan) <> '' AND char_length(alasan) <= 500
            )
        );
        CREATE INDEX koreksi_kedatangan_kedatangan_index
            ON koreksi_kedatangan (kedatangan_id, created_at)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
