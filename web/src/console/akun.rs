use laravel::console::{Console, command};
use laravel::db;

use crate::features::akun::domain::{PasswordBaru, Username};
use crate::features::akun::infrastructure::RepositoriPenggunaDatabase;
use crate::features::akun::use_cases::{BuatAkun, DataAkunBaru, GagalBuatAkun, JenisAkun};
use crate::features::dpd::infrastructure::RepositoriDpdDatabase;
use crate::features::dpd::use_cases::BuatDpd;
use crate::features::log::domain::KonteksAksi;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;

const PANJANG_PASSWORD: usize = 16;

/// Membuat akun Admin dengan password acak yang ditampilkan sekali (D-51).
#[command("akun:buat-admin")]
pub async fn buat_admin(
    /// Username login: 3–32 huruf kecil, angka, titik, garis bawah, atau strip.
    username: String,
    /// Nama yang tampil di aplikasi.
    nama_tampilan: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Ok(username) = Username::dari(&username) else {
        return gagal(
            console,
            "Username harus 3–32 huruf kecil, angka, titik, _ atau -.",
        );
    };
    let data = DataAkunBaru {
        username,
        nama_tampilan,
        jenis: JenisAkun::Admin,
        password: PasswordBaru::dari(&laravel::str::password(PANJANG_PASSWORD))?,
    };
    let hasil = simpan_admin(&data).await?;
    laporkan(console, hasil, &data.password)
}

/// Dijalankan dari terminal server, tanpa Admin yang login: pelaku di log kosong (LOG-01).
async fn simpan_admin(data: &DataAkunBaru) -> laravel::Result<Result<String, GagalBuatAkun>> {
    let dpd = BuatDpd::new(RepositoriWilayahDatabase, RepositoriDpdDatabase);
    let buat = BuatAkun::new(RepositoriPenggunaDatabase, dpd, RepositoriLogDatabase);
    let konteks = KonteksAksi::web(crate::waktu::sekarang(), None);
    db::transaction(async |_| Ok(buat.jalankan(data, &konteks).await)).await
}

fn laporkan(
    console: &mut Console,
    hasil: Result<String, GagalBuatAkun>,
    password: &PasswordBaru,
) -> laravel::Result<u8> {
    match hasil {
        Ok(_) => tampilkan_password(console, password),
        Err(GagalBuatAkun::NamaTampilanKosong) => gagal(console, "Nama tampilan wajib diisi."),
        Err(GagalBuatAkun::UsernameSudahAda) => gagal(console, "Username sudah dipakai."),
        Err(galat @ (GagalBuatAkun::Dpd(_) | GagalBuatAkun::Penyimpanan(_))) => Err(galat.into()),
    }
}

/// Password ke stdout (bisa ditangkap skrip), pesan ke stderr; password tidak pernah ke log.
fn tampilkan_password(console: &mut Console, password: &PasswordBaru) -> laravel::Result<u8> {
    console.success("Admin dibuat. Simpan password berikut; password tidak ditampilkan lagi.");
    console.line(password.nilai());
    Ok(0)
}

fn gagal(console: &mut Console, pesan: &str) -> laravel::Result<u8> {
    console.error(pesan);
    Ok(1)
}
