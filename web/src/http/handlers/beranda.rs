use laravel::inertia::{self, Page};

/// Halaman awal setelah login; nama dan menu datang dari props bersama `pengguna`.
#[laravel::auth::page(home)]
pub async fn show() -> Page {
    inertia::render("Beranda", ())
}
