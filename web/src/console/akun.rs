use laravel::console::{Console, command};

use crate::features::akun::domain::{AkunBaru, Role, Username};
use crate::features::akun::infrastructure::RepositoriPenggunaDatabase;
use crate::features::akun::use_cases::{BuatAkun, GagalBuatAkun};

const PANJANG_PASSWORD: usize = 16;

/// Membuat akun Admin dengan password acak yang ditampilkan sekali (D-51).
#[command("akun:buat-admin")]
pub async fn buat_admin(
    /// Username login, misalnya `admin`.
    username: String,
    /// Nama yang tampil di aplikasi.
    nama_tampilan: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Ok(username) = Username::dari(&username) else {
        console.error("Username tidak boleh kosong atau mengandung spasi.");
        return Ok(1);
    };
    let akun = AkunBaru {
        username,
        nama_tampilan,
        role: Role::Admin,
    };
    let password = laravel::str::password(PANJANG_PASSWORD);
    let hasil = BuatAkun::new(RepositoriPenggunaDatabase)
        .jalankan(&akun, &password)
        .await;
    laporkan(console, hasil, &password)
}

fn laporkan(
    console: &mut Console,
    hasil: Result<(), GagalBuatAkun>,
    password: &str,
) -> laravel::Result<u8> {
    match hasil {
        Ok(()) => tampilkan_password(console, password),
        Err(GagalBuatAkun::NamaTampilanKosong) => gagal(console, "Nama tampilan wajib diisi."),
        Err(GagalBuatAkun::UsernameSudahAda) => gagal(console, "Username sudah dipakai."),
        Err(galat @ GagalBuatAkun::Penyimpanan(_)) => Err(galat.into()),
    }
}

/// Password ke stdout (bisa ditangkap skrip), pesan ke stderr; password tidak pernah ke log.
fn tampilkan_password(console: &mut Console, password: &str) -> laravel::Result<u8> {
    console.success("Admin dibuat. Simpan password berikut; password tidak ditampilkan lagi.");
    console.line(password);
    Ok(0)
}

fn gagal(console: &mut Console, pesan: &str) -> laravel::Result<u8> {
    console.error(pesan);
    Ok(1)
}
