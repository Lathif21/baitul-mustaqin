//! AUTH-05, D-76: Admin mendaftarkan perangkat pos dan melihat daftarnya. Token baru dibawa ke
//! halaman rincian lewat flash sesi, ditampilkan sekali, dan tidak pernah masuk URL atau log.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::features::akun::domain::RingkasanPerangkat;
use crate::features::akun::infrastructure::{
    PembuatTokenAcak, Pengguna, RepositoriPerangkatDatabase,
};
use crate::features::akun::use_cases::{
    GagalKelolaPerangkat, KelolaPerangkat, LihatPerangkat, PortKelolaPerangkat,
};
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::http::konteks::konteks_oleh;
use crate::waktu::ke_timestamp;

/// Kunci flash token baru; hanya halaman rincian yang membacanya.
pub const KUNCI_TOKEN_BARU: &str = "token_perangkat_baru";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirPerangkat {
    #[validate(
        required.message("Nama perangkat wajib diisi."),
        max_length(100).message("Nama perangkat paling panjang 100 karakter.")
    )]
    nama: String,
}

pub type KelolaPerangkatDatabase =
    KelolaPerangkat<RepositoriPerangkatDatabase, PembuatTokenAcak, RepositoriLogDatabase>;

/// Perubahan perangkat atas nama Admin yang login; dicatat di log (LOG-01).
pub fn kelola_oleh(pengguna: &Pengguna) -> KelolaPerangkatDatabase {
    let port = PortKelolaPerangkat {
        perangkat: RepositoriPerangkatDatabase,
        pembuat_token: PembuatTokenAcak,
        log: RepositoriLogDatabase,
    };
    KelolaPerangkat::new(port, konteks_oleh(pengguna))
}

pub async fn index() -> laravel::Result<Page> {
    let perangkat = LihatPerangkat::new(RepositoriPerangkatDatabase)
        .daftar()
        .await?;
    let baris = perangkat
        .iter()
        .map(props_perangkat)
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(inertia::render(
        "perangkat/Daftar",
        props! { "perangkat" => baris },
    ))
}

pub async fn create() -> Page {
    inertia::render("perangkat/Baru", props! {})
}

pub async fn store(
    pengguna: Authenticated<Pengguna>,
    Valid(form): Valid<FormulirPerangkat>,
) -> laravel::Result<Redirect> {
    let kelola = kelola_oleh(&pengguna);
    let nama = form.nama.trim().to_owned();
    let terdaftar = db::transaction(async |_| Ok(kelola.daftarkan(&nama).await?)).await?;
    Ok(Redirect::to(format!("/perangkat/{}", terdaftar.id))
        .with("status", "Perangkat terdaftar. Salin tokennya sekarang.")
        .with(KUNCI_TOKEN_BARU, terdaftar.token.teks().to_owned()))
}

pub async fn show(session: Session, Params(id): Params<Uuid>) -> laravel::Result<Page> {
    let hasil = LihatPerangkat::new(RepositoriPerangkatDatabase)
        .temukan(&id.to_string())
        .await;
    let perangkat = hasil.map_err(galat_perangkat)?;
    Ok(inertia::render(
        "perangkat/Rincian",
        props! {
            "perangkat" => props_perangkat(&perangkat)?,
            "tokenBaru" => session.get::<String>(KUNCI_TOKEN_BARU),
        },
    ))
}

/// Perangkat yang tidak ada 404; galat lain diteruskan (500).
pub fn galat_perangkat(galat: GagalKelolaPerangkat) -> laravel::Error {
    match galat {
        GagalKelolaPerangkat::TidakDitemukan => laravel::abort(404),
        GagalKelolaPerangkat::Penyimpanan(galat) => galat.into(),
    }
}

fn props_perangkat(perangkat: &RingkasanPerangkat) -> laravel::Result<Value> {
    let sinkron = perangkat
        .terakhir_sinkron_at
        .map(ke_timestamp)
        .transpose()?;
    Ok(json!({
        "id": perangkat.id,
        "nama": perangkat.nama,
        "terakhirSinkronAt": sinkron.map(|waktu| waktu.to_string()),
        "isTokenDicabut": perangkat.token_dicabut_at.is_some(),
    }))
}
