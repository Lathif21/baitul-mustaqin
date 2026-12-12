use laravel::db::AnyTransaction;

/// Calon duplikat santri (SAN-07, OP-10, D-72): satu baris per pasangan, `santri_a_id` selalu yang
/// lebih kecil, agar pasangan yang sama tidak tercatat dua kali. Pasangan yang sudah diputuskan
/// tidak dibuka lagi. Indeks identitas lama dipakai deteksi alasan `nik`.
const SQL: &str = "CREATE TABLE calon_duplikat (
            id uuid PRIMARY KEY,
            santri_a_id uuid NOT NULL REFERENCES santri (id),
            santri_b_id uuid NOT NULL REFERENCES santri (id),
            alasan text NOT NULL,
            status text NOT NULL DEFAULT 'terbuka',
            diputuskan_oleh uuid NULL REFERENCES pengguna (id),
            diputuskan_at timestamptz NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT calon_duplikat_urut CHECK (santri_a_id < santri_b_id),
            CONSTRAINT calon_duplikat_alasan CHECK (alasan IN ('nama_tanggal_lahir', 'nik')),
            CONSTRAINT calon_duplikat_status
                CHECK (status IN ('terbuka', 'digabung', 'bukan_duplikat')),
            CONSTRAINT calon_duplikat_keputusan_lengkap CHECK (
                (status = 'terbuka') = (diputuskan_at IS NULL)
                AND (diputuskan_at IS NULL) = (diputuskan_oleh IS NULL)
            )
        );
        CREATE UNIQUE INDEX calon_duplikat_pasangan_unique
            ON calon_duplikat (santri_a_id, santri_b_id);
        CREATE INDEX calon_duplikat_santri_b_index ON calon_duplikat (santri_b_id);
        CREATE INDEX calon_duplikat_terbuka_index ON calon_duplikat (created_at)
            WHERE status = 'terbuka';
        CREATE INDEX santri_nomor_identitas_lama_index ON santri (btrim(nomor_identitas_lama))
            WHERE nomor_identitas_lama IS NOT NULL AND deleted_at IS NULL";

/// Pasangan dari santri yang sudah ada sebelum tabel ini dibuat (data lama hasil impor).
const ISI_AWAL: &str = "INSERT INTO calon_duplikat
            (id, santri_a_id, santri_b_id, alasan, status, created_at, updated_at)
        SELECT DISTINCT ON (p.a, p.b) uuidv7(), p.a, p.b, p.alasan, 'terbuka', now(), now()
        FROM (
            SELECT s.id AS a, o.id AS b, 'nama_tanggal_lahir' AS alasan
            FROM santri s
            JOIN santri o ON o.tanggal_lahir = s.tanggal_lahir AND o.id > s.id
            WHERE s.deleted_at IS NULL AND o.deleted_at IS NULL
              AND lower(regexp_replace(btrim(o.nama), '[[:space:]]+', ' ', 'g'))
                = lower(regexp_replace(btrim(s.nama), '[[:space:]]+', ' ', 'g'))
            UNION ALL
            SELECT least(s.id, o.id), greatest(s.id, o.id), 'nik'
            FROM santri s
            JOIN santri o ON o.nik = btrim(s.nomor_identitas_lama) AND o.id <> s.id
            WHERE s.deleted_at IS NULL AND o.deleted_at IS NULL
        ) p
        ORDER BY p.a, p.b, p.alasan";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    tx.query(ISI_AWAL).statement().await?;
    Ok(())
}
