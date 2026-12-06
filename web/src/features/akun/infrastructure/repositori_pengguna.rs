use laravel::db::{self, AnyRow};
use laravel::model::create;
use laravel::str::Uuid;

use crate::bersama::GalatPenyimpanan;
use crate::features::akun::domain::{
    AkunBaru, GagalSimpanPengguna, GagalUbahAkun, PasswordBaru, RepositoriPengguna, RingkasanAkun,
};

use super::Pengguna;

pub struct RepositoriPenggunaDatabase;

impl RepositoriPengguna for RepositoriPenggunaDatabase {
    async fn buat(
        &self,
        akun: &AkunBaru,
        password: &PasswordBaru,
    ) -> Result<String, GagalSimpanPengguna> {
        match sisipkan(akun, password).await {
            Ok(id) => Ok(id),
            Err(galat) if db::is_unique_violation(&galat) => {
                Err(GagalSimpanPengguna::UsernameSudahAda)
            }
            Err(galat) => Err(GalatPenyimpanan::dari(galat).into()),
        }
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanAkun>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT p.id::text AS id, p.username, p.nama_tampilan, p.role, d.nama AS nama_dpd,
                    p.aktif
             FROM pengguna p LEFT JOIN dpd d ON d.id = p.dpd_id
             WHERE p.id = {id}::uuid"
        )
        .select_one()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris
            .map(|baris| baca_ringkasan(&baris).map_err(GalatPenyimpanan::dari))
            .transpose()
    }

    async fn daftar(&self) -> Result<Vec<RingkasanAkun>, GalatPenyimpanan> {
        let baris = db::query!(
            "SELECT p.id::text AS id, p.username, p.nama_tampilan, p.role, d.nama AS nama_dpd,
                    p.aktif
             FROM pengguna p LEFT JOIN dpd d ON d.id = p.dpd_id
             ORDER BY p.role, p.username"
        )
        .select()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        baris
            .iter()
            .map(|baris| baca_ringkasan(baris).map_err(GalatPenyimpanan::dari))
            .collect()
    }

    async fn nonaktifkan(&self, id: &str) -> Result<(), GagalUbahAkun> {
        let hasil = db::transaction(async |_| nonaktifkan_bila_bukan_admin_terakhir(id).await);
        hasil.await.map_err(GalatPenyimpanan::dari)?
    }

    async fn aktifkan(&self, id: &str) -> Result<(), GagalUbahAkun> {
        let waktu = laravel::now().timestamp();
        let jumlah = db::query!(
            "UPDATE pengguna SET aktif = true, updated_at = {waktu} WHERE id = {id}::uuid"
        )
        .update()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        ada_yang_berubah(jumlah)
    }

    async fn ganti_password(&self, id: &str, password: &PasswordBaru) -> Result<(), GagalUbahAkun> {
        let hash = laravel::hash::make(password.nilai())
            .await
            .map_err(GalatPenyimpanan::dari)?;
        let waktu = laravel::now().timestamp();
        let jumlah = db::query!(
            "UPDATE pengguna SET password = {hash}, gagal_login = 0, terkunci_sampai = NULL,
                    updated_at = {waktu}
             WHERE id = {id}::uuid"
        )
        .update()
        .await
        .map_err(GalatPenyimpanan::dari)?;
        ada_yang_berubah(jumlah)
    }
}

fn ada_yang_berubah(jumlah: u64) -> Result<(), GagalUbahAkun> {
    if jumlah == 0 {
        return Err(GagalUbahAkun::TidakDitemukan);
    }
    Ok(())
}

/// Baris Admin aktif dikunci (`FOR UPDATE`), sehingga dua Admin yang saling menonaktifkan
/// bersamaan tidak bisa meninggalkan sistem tanpa Admin aktif.
async fn nonaktifkan_bila_bukan_admin_terakhir(
    id: &str,
) -> laravel::Result<Result<(), GagalUbahAkun>> {
    let admin_aktif =
        db::query!("SELECT id::text AS id FROM pengguna WHERE role = 'admin' AND aktif FOR UPDATE")
            .select()
            .await?;
    let is_admin_aktif = admin_aktif
        .iter()
        .any(|baris| baris.try_get::<String>("id").is_ok_and(|ada| ada == id));
    if is_admin_aktif && admin_aktif.len() == 1 {
        return Ok(Err(GagalUbahAkun::AdminAktifTerakhir));
    }
    let waktu = laravel::now().timestamp();
    let jumlah =
        db::query!("UPDATE pengguna SET aktif = false, updated_at = {waktu} WHERE id = {id}::uuid")
            .update()
            .await?;
    Ok(ada_yang_berubah(jumlah))
}

fn baca_ringkasan(baris: &AnyRow) -> laravel::Result<RingkasanAkun> {
    Ok(RingkasanAkun {
        id: baris.try_get("id")?,
        username: baris.try_get("username")?,
        nama_tampilan: baris.try_get("nama_tampilan")?,
        role: baris.try_get("role")?,
        nama_dpd: baris.try_get("nama_dpd")?,
        aktif: baris.try_get("aktif")?,
    })
}

/// Dalam savepoint, agar pelanggaran unik tidak membatalkan transaksi pemanggil.
async fn sisipkan(akun: &AkunBaru, password: &PasswordBaru) -> laravel::Result<String> {
    let dpd_id = akun.role.dpd_id().map(str::parse::<Uuid>).transpose()?;
    let pengguna = db::transaction(async |_| {
        create!(Pengguna {
            username: akun.username.nilai(),
            password: password.nilai(),
            remember_token: None,
            nama_tampilan: &akun.nama_tampilan,
            role: akun.role.nama(),
            dpd_id: dpd_id,
        })
        .await
    })
    .await?;
    Ok(pengguna.id.to_string())
}
