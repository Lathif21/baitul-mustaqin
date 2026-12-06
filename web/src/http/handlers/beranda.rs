use laravel::inertia::{self, Page, props};

/// Halaman awal sementara; diganti halaman login di tugas AUTH-01.
pub async fn show() -> Page {
    inertia::render("Beranda", props! {})
}
