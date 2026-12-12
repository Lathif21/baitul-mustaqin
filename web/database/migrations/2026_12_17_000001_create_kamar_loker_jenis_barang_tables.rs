use laravel::db::AnyTransaction;

/// Master kamar (KMR-01), loker, dan jenis barang (TTP-05, D-77). Tidak ada yang dihapus: kamar
/// dinonaktifkan, loker dan jenis barang tetap ada karena dipakai riwayat. `updated_at` menjadi
/// cursor tarik data aplikasi pos (OFF-03). Loker awal: PA-001…PA-100 putra dan PI-001…PI-100
/// putri; kode loker selalu `PA-` untuk putra dan `PI-` untuk putri.
const SQL: &str = "CREATE TABLE kamar (
            id uuid PRIMARY KEY,
            nomor text NOT NULL,
            jenis_kelamin text NOT NULL,
            aktif boolean NOT NULL DEFAULT true,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT kamar_nomor_terisi CHECK (btrim(nomor) <> ''),
            CONSTRAINT kamar_jenis_kelamin CHECK (jenis_kelamin IN ('L', 'P'))
        );
        CREATE UNIQUE INDEX kamar_nomor_unique ON kamar (lower(btrim(nomor)));
        CREATE INDEX kamar_updated_at_index ON kamar (updated_at);

        CREATE TABLE loker (
            id uuid PRIMARY KEY,
            kode text NOT NULL,
            jenis_kelamin text NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT loker_kode_unique UNIQUE (kode),
            CONSTRAINT loker_kode_sesuai_jenis CHECK (
                (jenis_kelamin = 'L' AND kode ~ '^PA-[0-9]{3,}$')
                OR (jenis_kelamin = 'P' AND kode ~ '^PI-[0-9]{3,}$')
            )
        );
        CREATE INDEX loker_updated_at_index ON loker (updated_at);
        INSERT INTO loker (id, kode, jenis_kelamin, created_at, updated_at)
        SELECT uuidv7(), awalan || '-' || lpad(nomor::text, 3, '0'), jenis, now(), now()
        FROM (VALUES ('PA', 'L'), ('PI', 'P')) AS jenis_loker (awalan, jenis),
             generate_series(1, 100) AS nomor;

        CREATE TABLE jenis_barang (
            id uuid PRIMARY KEY,
            nama text NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT jenis_barang_nama_terisi CHECK (btrim(nama) <> '')
        );
        CREATE UNIQUE INDEX jenis_barang_nama_unique ON jenis_barang (lower(btrim(nama)));
        CREATE INDEX jenis_barang_updated_at_index ON jenis_barang (updated_at)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
