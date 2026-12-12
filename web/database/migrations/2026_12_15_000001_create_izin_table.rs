use laravel::db::AnyTransaction;

/// Izin DPD (IZN-01 s.d. IZN-03, D-19): kedaluwarsa dihitung dari `kedaluwarsa_at`, tidak disimpan
/// sebagai status. Satu izin aktif per santri dijaga exclusion constraint pada rentang berlaku izin
/// berstatus `aktif`, bukan indeks unik, agar izin yang sudah kedaluwarsa (statusnya tetap `aktif`)
/// tidak menghalangi izin berikutnya. Penerbitan juga mengunci baris santri, jadi constraint ini
/// pengaman terakhir.
const SQL: &str = "CREATE TABLE izin (
            id uuid PRIMARY KEY,
            santri_id uuid NOT NULL REFERENCES santri (id),
            dpd_id uuid NOT NULL REFERENCES dpd (id),
            diterbitkan_oleh uuid NOT NULL REFERENCES pengguna (id),
            diterbitkan_at timestamptz NOT NULL,
            kedaluwarsa_at timestamptz NOT NULL,
            status text NOT NULL DEFAULT 'aktif',
            dibatalkan_oleh uuid NULL REFERENCES pengguna (id),
            dibatalkan_at timestamptz NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT izin_status CHECK (status IN ('aktif', 'dipakai', 'dibatalkan')),
            CONSTRAINT izin_masa_berlaku CHECK (kedaluwarsa_at > diterbitkan_at),
            CONSTRAINT izin_pembatalan_lengkap CHECK (
                (status = 'dibatalkan') = (dibatalkan_at IS NOT NULL)
                AND (dibatalkan_at IS NULL) = (dibatalkan_oleh IS NULL)
            ),
            CONSTRAINT izin_satu_aktif_per_santri EXCLUDE USING gist (
                santri_id WITH =,
                tstzrange(diterbitkan_at, kedaluwarsa_at) WITH &&
            ) WHERE (status = 'aktif')
        );
        CREATE INDEX izin_dpd_diterbitkan_index ON izin (dpd_id, diterbitkan_at);
        CREATE INDEX izin_diterbitkan_index ON izin (diterbitkan_at)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
