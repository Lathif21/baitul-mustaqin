use laravel::db::AnyTransaction;

/// NIK lama bisa 15 digit dengan struktur yang sama (NIK-01, D-81). `varchar(16)` karena `char(16)`
/// mengisi NIK 15 digit dengan spasi. Indeks unik `santri_nik_unique` dibangun ulang oleh
/// PostgreSQL saat tipe kolom berubah.
const SQL: &str = "ALTER TABLE santri DROP CONSTRAINT santri_nik_angka;
        ALTER TABLE santri ALTER COLUMN nik TYPE varchar(16);
        ALTER TABLE santri ADD CONSTRAINT santri_nik_angka CHECK (nik ~ '^[0-9]{15,16}$')";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
