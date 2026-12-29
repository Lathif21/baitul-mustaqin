//! Penggabungan calon duplikat (SAN-07, OP-10, D-72), dalam satu transaksi: pasangan ditutup,
//! santri lain dihapus lunak (nomornya tidak dipakai ulang), kolom kosong santri yang dipertahankan
//! diisi dari datanya, baris impornya dipindah, dan pasangan terbukanya yang lain ikut ditutup.

use laravel::db;

use crate::features::santri::domain::Penggabungan;

use super::calon_duplikat::catat_untuk;

pub(super) async fn gabungkan(g: &Penggabungan, oleh: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        if !tutup_pasangan(&g.calon_id, "digabung", oleh).await? {
            return Ok(false);
        }
        hapus_lunak(&g.dihapus_id).await?;
        isi_data_diri_kosong(g).await?;
        isi_riwayat_kosong(g).await?;
        pindahkan_sisa(g, oleh).await?;
        catat_untuk(&g.dipertahankan_id).await?;
        Ok(true)
    })
    .await
}

/// `false` bila pasangan itu sudah tidak terbuka (diputuskan lebih dulu).
pub(super) async fn tutup_pasangan(id: &str, status: &str, oleh: &str) -> laravel::Result<bool> {
    let jumlah = db::query!(
        "UPDATE calon_duplikat SET status = {status}, diputuskan_oleh = {oleh}::uuid,
             diputuskan_at = now(), updated_at = now()
         WHERE id = {id}::uuid AND status = 'terbuka'"
    )
    .update()
    .await?;
    Ok(jumlah > 0)
}

async fn hapus_lunak(id: &str) -> laravel::Result<()> {
    db::query!(
        "UPDATE santri SET deleted_at = now(), updated_at = now()
         WHERE id = {id}::uuid AND deleted_at IS NULL"
    )
    .update()
    .await
    .map(drop)
}

/// NIK pindah setelah santri lain dihapus lunak, karena NIK unik hanya di antara santri aktif.
/// Status NIK dan persetujuan ikut hanya bersama nilainya.
async fn isi_data_diri_kosong(g: &Penggabungan) -> laravel::Result<()> {
    let (tetap, hapus) = (&g.dipertahankan_id, &g.dihapus_id);
    db::query!(
        "UPDATE santri p SET tempat_lahir = COALESCE(p.tempat_lahir, h.tempat_lahir),
             tanggal_lahir = COALESCE(p.tanggal_lahir, h.tanggal_lahir),
             pekerjaan = COALESCE(p.pekerjaan, h.pekerjaan),
             nik = COALESCE(p.nik, h.nik),
             status_nik = CASE WHEN p.nik IS NULL THEN h.status_nik ELSE p.status_nik END,
             no_hp = COALESCE(p.no_hp, h.no_hp), email = COALESCE(p.email, h.email),
             foto_path = COALESCE(p.foto_path, h.foto_path),
             persetujuan_at = COALESCE(p.persetujuan_at, h.persetujuan_at),
             persetujuan_oleh = CASE WHEN p.persetujuan_at IS NULL
                 THEN h.persetujuan_oleh ELSE p.persetujuan_oleh END,
             updated_at = now()
         FROM santri h WHERE p.id = {tetap}::uuid AND h.id = {hapus}::uuid"
    )
    .update()
    .await
    .map(drop)
}

/// Tanda cek kedatangan ikut hanya bila jumlahnya ikut; jenis identitas lama hanya bersama
/// nomornya.
async fn isi_riwayat_kosong(g: &Penggabungan) -> laravel::Result<()> {
    let (tetap, hapus) = (&g.dipertahankan_id, &g.dihapus_id);
    db::query!(
        "UPDATE santri p
         SET tanggal_masuk_pertama = COALESCE(p.tanggal_masuk_pertama, h.tanggal_masuk_pertama),
             dpd_pendaftar_id = COALESCE(p.dpd_pendaftar_id, h.dpd_pendaftar_id),
             perlu_cek_kedatangan = CASE WHEN p.jumlah_kedatangan_sebelumnya IS NULL
                 THEN h.perlu_cek_kedatangan ELSE p.perlu_cek_kedatangan END,
             jumlah_kedatangan_sebelumnya =
                 COALESCE(p.jumlah_kedatangan_sebelumnya, h.jumlah_kedatangan_sebelumnya),
             nomor_lama = COALESCE(p.nomor_lama, h.nomor_lama),
             jenis_identitas_lama = CASE WHEN p.nomor_identitas_lama IS NULL
                 THEN h.jenis_identitas_lama ELSE p.jenis_identitas_lama END,
             nomor_identitas_lama = COALESCE(p.nomor_identitas_lama, h.nomor_identitas_lama)
         FROM santri h WHERE p.id = {tetap}::uuid AND h.id = {hapus}::uuid"
    )
    .update()
    .await
    .map(drop)
}

/// Baris impor menunjuk santri yang dipertahankan, agar impor ulang memperbarui santri itu
/// (D-71). Statusnya menjadi `diperbarui`, agar santri yang didaftarkan lewat web tetap dihitung
/// santri baru di beranda (D-68). Pasangan terbuka lain dari santri yang dihapus ikut ditutup.
async fn pindahkan_sisa(g: &Penggabungan, oleh: &str) -> laravel::Result<()> {
    let (tetap, hapus) = (&g.dipertahankan_id, &g.dihapus_id);
    db::query!(
        "UPDATE impor_baris SET santri_id = {tetap}::uuid, status = 'diperbarui'
         WHERE santri_id = {hapus}::uuid"
    )
    .update()
    .await?;
    db::query!(
        "UPDATE calon_duplikat SET status = 'digabung', diputuskan_oleh = {oleh}::uuid,
             diputuskan_at = now(), updated_at = now()
         WHERE status = 'terbuka' AND {hapus}::uuid IN (santri_a_id, santri_b_id)"
    )
    .update()
    .await
    .map(drop)
}
