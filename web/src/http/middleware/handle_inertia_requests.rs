use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let pengguna: Option<Pengguna> = request.user().await?;
        Ok(props! {
            name => laravel::config().app.name.clone(),
            pengguna => pengguna.as_ref().map(pengguna_bersama),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            galat => request.session().ok().and_then(|session| session.get::<String>("galat")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// Hanya yang dipakai layout: nama di kepala halaman dan menu Admin (UI-02).
fn pengguna_bersama(pengguna: &Pengguna) -> Value {
    json!({
        "namaTampilan": pengguna.nama_tampilan,
        "isAdmin": pengguna.is_admin(),
    })
}
