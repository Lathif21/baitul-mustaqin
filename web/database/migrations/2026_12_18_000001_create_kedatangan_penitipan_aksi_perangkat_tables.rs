use laravel::db::AnyTransaction;

/// Tabel yang ditulis aksi perangkat pos (OFF-02, D-78): kedatangan, penitipan dan barangnya,
/// aksi perangkat (idempotensi), dan alias jenis barang yang digabung saat sinkron. ID kedatangan,
/// penitipan, barang, dan aksi dibuat perangkat. `updated_at` menjadi cursor tarik data pos
/// (OFF-03), termasuk untuk santri dan izin yang sebelumnya belum berindeks.
const SQL: &str = "CREATE TABLE kedatangan (
            id uuid PRIMARY KEY,
            santri_id uuid NOT NULL REFERENCES santri (id),
            izin_id uuid NOT NULL REFERENCES izin (id),
            kamar_id uuid NOT NULL REFERENCES kamar (id),
            domisili_id uuid NOT NULL REFERENCES domisili (id),
            waktu_masuk timestamptz NOT NULL,
            waktu_keluar timestamptz NULL,
            dicatat_masuk_oleh uuid NOT NULL REFERENCES pengguna (id),
            dicatat_keluar_oleh uuid NULL REFERENCES pengguna (id),
            perangkat_id uuid NOT NULL REFERENCES perangkat (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT kedatangan_izin_unique UNIQUE (izin_id),
            CONSTRAINT kedatangan_keluar_setelah_masuk CHECK (waktu_keluar > waktu_masuk),
            CONSTRAINT kedatangan_keluar_lengkap CHECK (
                (waktu_keluar IS NULL) = (dicatat_keluar_oleh IS NULL)
            ),
            CONSTRAINT kedatangan_tidak_tumpang_tindih EXCLUDE USING gist (
                santri_id WITH =,
                tstzrange(waktu_masuk, waktu_keluar) WITH &&
            )
        );
        CREATE UNIQUE INDEX kedatangan_satu_aktif_per_santri ON kedatangan (santri_id)
            WHERE waktu_keluar IS NULL;
        CREATE INDEX kedatangan_kamar_index ON kedatangan (kamar_id, waktu_masuk);
        CREATE INDEX kedatangan_updated_at_index ON kedatangan (updated_at);

        CREATE TABLE penitipan (
            id uuid PRIMARY KEY,
            kedatangan_id uuid NOT NULL REFERENCES kedatangan (id),
            loker_id uuid NOT NULL REFERENCES loker (id),
            kode_tanda_terima text NOT NULL,
            dititipkan_at timestamptz NOT NULL,
            diambil_at timestamptz NULL,
            cara_ambil text NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT penitipan_kedatangan_unique UNIQUE (kedatangan_id),
            CONSTRAINT penitipan_kode_tanda_terima_unique UNIQUE (kode_tanda_terima),
            CONSTRAINT penitipan_diambil_setelah_dititipkan CHECK (diambil_at >= dititipkan_at),
            CONSTRAINT penitipan_cara_ambil CHECK (
                cara_ambil IN ('tanda_terima', 'kartu_santri')
            ),
            CONSTRAINT penitipan_pengambilan_lengkap CHECK (
                (diambil_at IS NULL) = (cara_ambil IS NULL)
            )
        );
        CREATE INDEX penitipan_loker_aktif_index ON penitipan (loker_id) WHERE diambil_at IS NULL;
        CREATE INDEX penitipan_updated_at_index ON penitipan (updated_at);

        CREATE TABLE barang_titipan (
            id uuid PRIMARY KEY,
            penitipan_id uuid NOT NULL REFERENCES penitipan (id),
            jenis_barang_id uuid NOT NULL REFERENCES jenis_barang (id),
            jumlah integer NOT NULL,
            keterangan text NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT barang_titipan_jumlah_positif CHECK (jumlah > 0)
        );
        CREATE INDEX barang_titipan_penitipan_index ON barang_titipan (penitipan_id);

        CREATE TABLE jenis_barang_alias (
            id uuid PRIMARY KEY,
            jenis_barang_id uuid NOT NULL REFERENCES jenis_barang (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        CREATE INDEX jenis_barang_alias_updated_at_index ON jenis_barang_alias (updated_at);

        CREATE TABLE aksi_perangkat (
            id uuid PRIMARY KEY,
            perangkat_id uuid NOT NULL REFERENCES perangkat (id),
            pengguna_id uuid NULL REFERENCES pengguna (id),
            jenis text NOT NULL,
            isi jsonb NOT NULL,
            terjadi_at timestamptz NOT NULL,
            status text NOT NULL,
            alasan_tolak text NULL,
            hasil jsonb NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT aksi_perangkat_status CHECK (status IN ('diterima', 'ditolak', 'ditinjau')),
            CONSTRAINT aksi_perangkat_alasan_tolak CHECK (
                (status = 'diterima') = (alasan_tolak IS NULL)
            )
        );
        CREATE INDEX aksi_perangkat_status_index ON aksi_perangkat (status, created_at);

        CREATE INDEX santri_updated_at_index ON santri (updated_at);
        CREATE INDEX izin_updated_at_index ON izin (updated_at)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
