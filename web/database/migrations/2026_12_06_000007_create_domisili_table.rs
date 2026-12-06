use laravel::db::AnyTransaction;

/// Riwayat domisili santri (D-12, WIL-02). `kode_kabkota` disalin dari desa untuk laporan dan
/// cakupan DPD (D-55); satu domisili terkini (`berlaku_sampai` null) per santri.
const SQL: &str = "CREATE TABLE domisili (
            id uuid PRIMARY KEY,
            santri_id uuid NOT NULL REFERENCES santri (id),
            kode_desa text NULL REFERENCES wilayah (kode),
            kode_kabkota text NOT NULL REFERENCES wilayah (kode),
            alamat_detail text NULL,
            rt text NULL,
            rw text NULL,
            berlaku_sejak date NOT NULL,
            berlaku_sampai date NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT domisili_kode_kabkota CHECK (kode_kabkota ~ '^[0-9]{4}$'),
            CONSTRAINT domisili_desa_di_kabkota CHECK (
                kode_desa IS NULL
                OR (kode_desa ~ '^[0-9]{10}$' AND left(kode_desa, 4) = kode_kabkota)
            ),
            CONSTRAINT domisili_rentang
                CHECK (berlaku_sampai IS NULL OR berlaku_sampai >= berlaku_sejak)
        );
        CREATE UNIQUE INDEX domisili_terkini_unique ON domisili (santri_id)
            WHERE berlaku_sampai IS NULL;
        CREATE INDEX domisili_kabkota_terkini_index ON domisili (kode_kabkota)
            WHERE berlaku_sampai IS NULL;
        CREATE INDEX domisili_kode_desa_index ON domisili (kode_desa)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
