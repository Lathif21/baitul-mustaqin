//! NIK-03, OP-04, D-74: Admin atau DPD wilayahnya melengkapi NIK santri yang belum punya NIK,
//! dengan persetujuan UU PDP bila belum tercatat. Santri di luar cakupan 404 (D-55).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::akun::domain::CakupanWilayah;
use crate::features::akun::infrastructure::Pengguna;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::nik::infrastructure::RepositoriPemilikNikDatabase;
use crate::features::nik::use_cases::ValidasiNik;
use crate::features::santri::domain::SantriUntukNik;
use crate::features::santri::infrastructure::RepositoriLengkapiNikDatabase;
use crate::features::santri::use_cases::{
    GagalLengkapiNik, IsianLengkapiNik, LengkapiNik, LihatSantriUntukNik, Pelaku, PortLengkapiNik,
};
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;
use crate::http::cakupan::cakupan_untuk;
use crate::http::handlers::domisili_santri::{profil_atau_404, props_santri};
use crate::http::handlers::pendaftaran_santri::{KUNCI_PEMILIK_NIK, isian_tidak_sah};
use crate::http::konteks::konteks_oleh;

const SUDAH_BER_NIK: &str = "Santri ini sudah punya NIK.";
const PESAN_NIK_DIPAKAI: &str =
    "NIK sudah dipakai santri lain di wilayah Anda. Buka profilnya lewat tautan di bawah.";

#[laravel::input]
#[validate(anyone)]
pub struct FormulirNik {
    #[validate(required.message("NIK wajib diisi."))]
    nik: String,
    #[serde(default)]
    persetujuan: bool,
}

/// Santri yang sudah ber-NIK kembali ke profilnya dengan pesan.
pub async fn edit(
    pengguna: Authenticated<Pengguna>,
    session: Session,
    Params(id): Params<Uuid>,
) -> laravel::Result<Response> {
    let (id, cakupan) = (id.to_string(), cakupan_untuk(&pengguna).await?);
    let profil = profil_atau_404(&id, &cakupan).await?;
    let santri = santri_atau_404(&id, &cakupan).await?;
    if santri.is_ber_nik {
        return Ok(kembali_ke_profil(&id)
            .with("galat", SUDAH_BER_NIK)
            .into_response());
    }
    let halaman: Page = inertia::render(
        "santri/LengkapiNik",
        props! {
            "santri" => props_santri(&profil),
            "perluPersetujuan" => !santri.is_ada_persetujuan,
            "pemilikNik" => session.get::<String>(KUNCI_PEMILIK_NIK),
        },
    );
    Ok(halaman.into_response())
}

async fn santri_atau_404(id: &str, cakupan: &CakupanWilayah) -> laravel::Result<SantriUntukNik> {
    let santri = LihatSantriUntukNik::new(RepositoriLengkapiNikDatabase)
        .jalankan(id, cakupan)
        .await?;
    santri.ok_or_else(|| laravel::abort(404))
}

/// NIK, persetujuan, dan lognya tersimpan dalam satu transaksi.
pub async fn update(
    pengguna: Authenticated<Pengguna>,
    Params(id): Params<Uuid>,
    Valid(form): Valid<FormulirNik>,
) -> laravel::Result<Redirect> {
    let isian = IsianLengkapiNik {
        santri_id: id.to_string(),
        nik: form.nik,
        is_setuju: form.persetujuan,
    };
    let (cakupan, konteks) = (cakupan_untuk(&pengguna).await?, konteks_oleh(&pengguna));
    let pelaku = Pelaku {
        konteks: &konteks,
        cakupan: &cakupan,
    };
    let lengkapi = lengkapi_nik();
    let hasil = db::transaction(async |_| Ok(lengkapi.jalankan(&isian, &pelaku).await?)).await;
    match hasil {
        Ok(()) => Ok(kembali_ke_profil(&isian.santri_id).with("status", "NIK tersimpan.")),
        Err(galat) => tanggapi_galat(galat, &isian.santri_id),
    }
}

type LengkapiNikDatabase = LengkapiNik<
    RepositoriLengkapiNikDatabase,
    RepositoriWilayahDatabase,
    RepositoriPemilikNikDatabase,
    RepositoriLogDatabase,
>;

fn lengkapi_nik() -> LengkapiNikDatabase {
    LengkapiNik::new(PortLengkapiNik {
        santri: RepositoriLengkapiNikDatabase,
        validasi_nik: ValidasiNik::new(RepositoriWilayahDatabase, RepositoriPemilikNikDatabase),
        log: RepositoriLogDatabase,
    })
}

fn kembali_ke_profil(id: &str) -> Redirect {
    Redirect::to(format!("/santri/{id}"))
}

/// NIK milik santri yang terlihat oleh pengguna kembali ke formulir dengan tautan ke pemiliknya
/// (NIK-02); galat isian lain ditandai per isian; santri di luar cakupan 404.
fn tanggapi_galat(galat: laravel::Error, santri_id: &str) -> laravel::Result<Redirect> {
    match galat.downcast_ref::<GagalLengkapiNik>() {
        Some(GagalLengkapiNik::Isian {
            pemilik_nik: Some(pemilik),
            ..
        }) => Ok(Redirect::to(format!("/santri/{santri_id}/nik"))
            .with("galat", PESAN_NIK_DIPAKAI)
            .with(KUNCI_PEMILIK_NIK, pemilik.clone())),
        Some(GagalLengkapiNik::Isian { galat, .. }) => Err(isian_tidak_sah(galat).into()),
        Some(GagalLengkapiNik::SudahBerNik) => {
            Ok(kembali_ke_profil(santri_id).with("galat", SUDAH_BER_NIK))
        }
        Some(GagalLengkapiNik::SantriTidakDitemukan) => Err(laravel::abort(404)),
        Some(GagalLengkapiNik::TanpaPencatat | GagalLengkapiNik::Penyimpanan(_)) | None => {
            Err(galat)
        }
    }
}
