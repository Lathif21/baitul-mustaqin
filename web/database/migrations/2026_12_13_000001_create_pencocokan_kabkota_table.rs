use laravel::db::AnyTransaction;

/// Keputusan pencocokan teks kab/kota data lama ke kode Kemendagri (IMP-03, D-69). Satu baris per
/// teks: berlaku untuk semua baris impor dengan teks yang sama. `kode_kabkota` kosong = masih di
/// antrean manual; `diputuskan_oleh` kosong = dicocokkan otomatis.
const SQL: &str = "CREATE TABLE pencocokan_kabkota (
            id uuid PRIMARY KEY,
            teks_asli text NOT NULL,
            kode_kabkota text NULL REFERENCES wilayah (kode),
            diputuskan_oleh uuid NULL REFERENCES pengguna (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT pencocokan_kabkota_teks_terisi CHECK (teks_asli <> ''),
            CONSTRAINT pencocokan_kabkota_kode CHECK (kode_kabkota ~ '^[0-9]{4}$'),
            CONSTRAINT pencocokan_kabkota_manual_berkode CHECK (
                diputuskan_oleh IS NULL OR kode_kabkota IS NOT NULL
            )
        );
        CREATE UNIQUE INDEX pencocokan_kabkota_teks_unique ON pencocokan_kabkota (teks_asli)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
