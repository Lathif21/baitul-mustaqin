use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    akun, akun_baru, beranda, cari_santri, daftar_santri, foto_santri, impor,
    kedatangan_sebelumnya, kelola_akun, koreksi_alamat, log, pencocokan_kabkota, pindah_domisili,
    profil_santri, reset_password, santri_baru, simpan_impor,
};
use crate::http::middleware::{hanya_admin, hanya_akun_aktif};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/masuk", akun::show_masuk);
        route.post("/masuk", akun::masuk);
    });

    route
        .middleware((Authenticate, hanya_akun_aktif))
        .group(|route| {
            route.get("/", beranda::show);
            route.post("/keluar", akun::keluar);
            rute_santri(route);
            route.middleware(hanya_admin).group(rute_pusat);
        });

    route.fallback(async || laravel::abort(404));
}

/// Santri untuk Admin dan DPD; setiap handler membatasi data dengan cakupan wilayah (D-55).
fn rute_santri(route: &mut Router) {
    route.get("/santri", daftar_santri::index);
    route.get("/santri/baru", santri_baru::create);
    route.post("/santri", santri_baru::store);
    route.get("/santri/cari", cari_santri::index);
    route.post("/santri/cari", cari_santri::store);
    route.get("/santri/{santri}", profil_santri::show);
    route.get("/santri/{santri}/foto", foto_santri::show);
    route.get("/santri/{santri}/domisili/pindah", pindah_domisili::create);
    route.post("/santri/{santri}/domisili/pindah", pindah_domisili::store);
    route.get("/santri/{santri}/domisili/koreksi", koreksi_alamat::create);
    route.post("/santri/{santri}/domisili/koreksi", koreksi_alamat::store);
}

/// Fitur pusat, khusus Admin (AUTH-04): kelola akun, log, impor data lama, dan kedatangan
/// sebelumnya santri (SAN-06) sekarang; kamar, loker, kartu, laporan pusat, dan perangkat masuk
/// ke sini. Rute santri lain tidak di sini: Admin dan DPD memakainya dengan cakupan wilayah
/// (D-55).
fn rute_pusat(route: &mut Router) {
    route.get("/akun", kelola_akun::index);
    route.get("/akun/buat", akun_baru::create);
    route.post("/akun", akun_baru::store);
    route.get("/akun/{akun}/password", reset_password::edit);
    route.put("/akun/{akun}/password", reset_password::update);
    route.post("/akun/{akun}/nonaktifkan", kelola_akun::nonaktifkan);
    route.post("/akun/{akun}/aktifkan", kelola_akun::aktifkan);
    route.get("/log", log::index);
    route.get("/impor", impor::index);
    route.post("/impor", impor::store);
    route.get("/impor/kabkota", pencocokan_kabkota::index);
    route.get("/impor/kabkota/{pencocokan}", pencocokan_kabkota::edit);
    route.post("/impor/kabkota/{pencocokan}", pencocokan_kabkota::update);
    route.get("/impor/{batch}", impor::show);
    route.post("/impor/{batch}/simpan", simpan_impor::store);
    let kedatangan = "/santri/{santri}/kedatangan-sebelumnya";
    route.get(kedatangan, kedatangan_sebelumnya::edit);
    route.post(kedatangan, kedatangan_sebelumnya::update);
}
