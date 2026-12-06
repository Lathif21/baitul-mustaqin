use laravel::db::AnyTransaction;

/// Wilayah Kemendagri (WIL-01, D-11): kode tanpa titik sebagai primary key, bukan UUID. CHECK
/// mengikat tingkat pada panjang kode dan kode induk pada awalan kodenya.
const SQL: &str = "CREATE TABLE wilayah (
            kode text PRIMARY KEY,
            nama text NOT NULL,
            tingkat text NOT NULL,
            kode_induk text REFERENCES wilayah (kode),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            -- Target foreign key komposit dpd(kode_kabkota, tingkat).
            CONSTRAINT wilayah_kode_tingkat_unique UNIQUE (kode, tingkat),
            CONSTRAINT wilayah_kode_cocok_tingkat CHECK (
                (tingkat = 'provinsi' AND kode ~ '^[0-9]{2}$' AND kode_induk IS NULL)
                OR (tingkat = 'kabkota' AND kode ~ '^[0-9]{4}$' AND kode_induk = left(kode, 2))
                OR (tingkat = 'kecamatan' AND kode ~ '^[0-9]{6}$' AND kode_induk = left(kode, 4))
                OR (tingkat = 'desa' AND kode ~ '^[0-9]{10}$' AND kode_induk = left(kode, 6))
            )
        );
        CREATE INDEX wilayah_kode_induk_index ON wilayah (kode_induk);";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared()
    .await?;
    Ok(())
}
