use laravel::db::AnyTransaction;

/// Akun web dan pos (AUTH-01, AUTH-02). Username disimpan dalam huruf kecil; akun DPD wajib
/// terhubung ke tepat satu DPD dan akun Admin tidak boleh punya DPD. `gagal_login` dan
/// `terkunci_sampai` menyimpan kunci akun (OP-08).
const SQL: &str = "CREATE TABLE pengguna (
            id uuid PRIMARY KEY,
            username text NOT NULL UNIQUE,
            password text NOT NULL,
            remember_token text NULL,
            nama_tampilan text NOT NULL,
            role text NOT NULL,
            dpd_id uuid NULL REFERENCES dpd (id),
            aktif boolean NOT NULL DEFAULT true,
            gagal_login integer NOT NULL DEFAULT 0,
            terkunci_sampai timestamptz NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CONSTRAINT pengguna_username_huruf_kecil CHECK (username = lower(username)),
            CONSTRAINT pengguna_role CHECK (role IN ('admin', 'dpd')),
            CONSTRAINT pengguna_dpd_sesuai_role CHECK (
                (role = 'admin' AND dpd_id IS NULL) OR (role = 'dpd' AND dpd_id IS NOT NULL)
            ),
            CONSTRAINT pengguna_gagal_login_tidak_negatif CHECK (gagal_login >= 0)
        )";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).statement().await?;
    Ok(())
}
