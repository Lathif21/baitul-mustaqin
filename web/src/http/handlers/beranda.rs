use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::features::akun::infrastructure::Pengguna;

/// Halaman awal setelah login.
#[laravel::auth::page(home)]
pub async fn show(pengguna: Authenticated<Pengguna>) -> Page {
    inertia::render(
        "Beranda",
        props! {
            "namaTampilan" => &pengguna.nama_tampilan,
            "isAdmin" => pengguna.is_admin(),
        },
    )
}
