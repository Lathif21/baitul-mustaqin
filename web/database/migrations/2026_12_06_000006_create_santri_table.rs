use laravel::db::AnyTransaction;

/// Santri (SAN-01, D-14, D-60). Kolom data lama (nomor dan identitas lama, `perlu_cek_kedatangan`)
/// ikut dibuat agar impor (Langkah 3) tidak mengubah tabel. NIK unik di antara santri yang belum
/// dihapus lunak (NIK-02, OP-10); nomor santri unik selamanya karena tidak pernah dipakai ulang.
const SQL: &str = "CREATE TABLE santri (
            id uuid PRIMARY KEY,
            nomor_santri char(13) NULL UNIQUE,
            nama text NOT NULL,
            jenis_kelamin text NOT NULL,
            tempat_lahir text NULL,
            tanggal_lahir date NULL,
            pekerjaan text NULL,
            nik char(16) NULL,
            status_nik text NOT NULL DEFAULT 'belum_diisi',
            no_hp text NULL,
            email text NULL,
            foto_path text NULL,
            tanggal_masuk_pertama date NULL,
            dpd_pendaftar_id uuid NULL REFERENCES dpd (id),
            jumlah_kedatangan_sebelumnya integer NULL,
            perlu_cek_kedatangan boolean NOT NULL DEFAULT false,
            persetujuan_at timestamptz NULL,
            persetujuan_oleh uuid NULL REFERENCES pengguna (id),
            nomor_lama text NULL,
            jenis_identitas_lama text NULL,
            nomor_identitas_lama text NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            deleted_at timestamptz NULL,
            CONSTRAINT santri_nomor_angka CHECK (nomor_santri ~ '^[0-9]{13}$'),
            CONSTRAINT santri_nama_terisi CHECK (btrim(nama) <> ''),
            CONSTRAINT santri_jenis_kelamin CHECK (jenis_kelamin IN ('L', 'P')),
            CONSTRAINT santri_nik_angka CHECK (nik ~ '^[0-9]{16}$'),
            CONSTRAINT santri_status_nik CHECK (
                status_nik IN ('belum_diisi', 'valid_lokal', 'terverifikasi_dukcapil')
            ),
            CONSTRAINT santri_status_nik_sesuai_nik
                CHECK ((nik IS NULL) = (status_nik = 'belum_diisi')),
            CONSTRAINT santri_jumlah_kedatangan_tidak_negatif
                CHECK (jumlah_kedatangan_sebelumnya >= 0),
            CONSTRAINT santri_persetujuan_lengkap
                CHECK ((persetujuan_at IS NULL) = (persetujuan_oleh IS NULL))
        );
        CREATE UNIQUE INDEX santri_nik_unique ON santri (nik) WHERE deleted_at IS NULL;
        CREATE INDEX santri_nama_tanggal_lahir_index ON santri (lower(nama), tanggal_lahir);
        CREATE INDEX santri_dpd_pendaftar_index ON santri (dpd_pendaftar_id)";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}
