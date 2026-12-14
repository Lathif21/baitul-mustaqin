use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::features::akun::infrastructure::Pengguna;
use crate::features::sinkron::infrastructure::RepositoriTinjauanDatabase;
use crate::features::sinkron::use_cases::HitungPerluDitinjau;
use crate::http::cakupan::cakupan_untuk;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let pengguna: Option<Pengguna> = request.user().await?;
        let perlu_ditinjau = match &pengguna {
            Some(pengguna) => Some(perlu_ditinjau(pengguna).await?),
            None => None,
        };
        Ok(props! {
            name => laravel::config().app.name.clone(),
            pengguna => pengguna.as_ref().map(pengguna_bersama),
            perluDitinjau => perlu_ditinjau,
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

/// Jumlah aksi pos yang menunggu tinjauan dalam cakupan pengguna, untuk menu (OFF-02, D-83).
async fn perlu_ditinjau(pengguna: &Pengguna) -> laravel::Result<u64> {
    let cakupan = cakupan_untuk(pengguna).await?;
    let jumlah = HitungPerluDitinjau::new(RepositoriTinjauanDatabase)
        .jalankan(&cakupan)
        .await?;
    Ok(jumlah)
}
