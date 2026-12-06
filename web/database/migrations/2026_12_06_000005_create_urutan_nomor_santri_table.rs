use laravel::db::AnyTransaction;

/// Penghitung `NNN` nomor santri per tanggal pendaftaran per DPD (SAN-02, D-58). `kode_dpd` adalah
/// kode kab/kota Kemendagri di nomor santri. Foreign key ke `wilayah`, bukan ke `dpd`: data lama
/// (IMP-04) memakai kab/kota domisili yang belum tentu punya DPD. CHECK menolak urutan di atas 999
/// walau aplikasi lalai.
const SQL: &str = "CREATE TABLE urutan_nomor_santri (
            tanggal date NOT NULL,
            kode_dpd text NOT NULL REFERENCES wilayah (kode),
            terakhir integer NOT NULL,
            PRIMARY KEY (tanggal, kode_dpd),
            CONSTRAINT urutan_nomor_santri_kode_kabkota CHECK (kode_dpd ~ '^[0-9]{4}$'),
            CONSTRAINT urutan_nomor_santri_terakhir CHECK (terakhir BETWEEN 1 AND 999)
        )";

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).statement().await?;
    Ok(())
}
