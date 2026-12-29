use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    aksi_pos, akun, akun_baru, beranda, calon_duplikat, cari_santri, daftar_izin, daftar_santri,
    foto_santri, hapus_santri, impor, izin, jenis_barang, kamar, kartu_santri,
    kedatangan_sebelumnya, kejadian_penitipan, kelola_akun, koreksi_alamat, koreksi_kedatangan,
    laporan, laporan_daerah, laporan_kamar, laporan_penitipan, laporan_pusat, lengkapi_nik, log,
    loker, pencocokan_kabkota, perangkat, pindah_domisili, profil_santri, putuskan_duplikat,
    reset_password, riwayat_kamar, santri_baru, simpan_impor, token_perangkat, ubah_santri,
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
            rute_izin(route);
            route.get("/laporan", laporan::index);
            route.get("/laporan/daerah", laporan_daerah::ekspor);
            route.get("/aksi-pos", aksi_pos::index);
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
    route.get("/santri/duplikat", calon_duplikat::index);
    route.get("/santri/duplikat/{calon}", calon_duplikat::show);
    route.get("/santri/{santri}", profil_santri::show);
    route.get("/santri/{santri}/foto", foto_santri::show);
    route.get("/santri/{santri}/nik", lengkapi_nik::edit);
    route.post("/santri/{santri}/nik", lengkapi_nik::update);
    route.get("/santri/{santri}/domisili/pindah", pindah_domisili::create);
    route.post("/santri/{santri}/domisili/pindah", pindah_domisili::store);
    route.get("/santri/{santri}/domisili/koreksi", koreksi_alamat::create);
    route.post("/santri/{santri}/domisili/koreksi", koreksi_alamat::store);
}

/// Izin DPD (IZN-01 s.d. IZN-03) untuk Admin dan DPD; handler membatasi dengan cakupan (D-55).
fn rute_izin(route: &mut Router) {
    route.get("/izin", daftar_izin::index);
    route.post("/izin/{izin}/batalkan", izin::batalkan);
    route.get("/santri/{santri}/izin", izin::create);
    route.post("/santri/{santri}/izin", izin::store);
}

/// Fitur pusat, khusus Admin (AUTH-04): kelola akun, log, impor data lama, dan keputusan santri
/// pusat sekarang; perangkat pos; kamar, loker, kartu, dan laporan pusat masuk ke sini. Rute santri
/// lain tidak di sini: Admin dan DPD memakainya dengan cakupan wilayah (D-55).
fn rute_pusat(route: &mut Router) {
    rute_data_pribadi(route);
    route.get("/akun", kelola_akun::index);
    route.get("/akun/buat", akun_baru::create);
    route.post("/akun", akun_baru::store);
    route.get("/akun/{akun}/password", reset_password::edit);
    route.put("/akun/{akun}/password", reset_password::update);
    route.post("/akun/{akun}/nonaktifkan", kelola_akun::nonaktifkan);
    route.post("/akun/{akun}/aktifkan", kelola_akun::aktifkan);
    route.get("/log", log::index);
    rute_impor(route);
    rute_perangkat(route);
    rute_santri_pusat(route);
    rute_kamar(route);
    rute_penitipan(route);
    rute_kedatangan(route);
    rute_laporan_pusat(route);
    route.get("/aksi-pos/{aksi}/tinjau", aksi_pos::edit);
    route.post("/aksi-pos/{aksi}/tinjau", aksi_pos::update);
}

/// Hak koreksi dan hak hapus data pribadi santri (UU PDP, D-100, D-101), khusus Admin.
fn rute_data_pribadi(route: &mut Router) {
    route.get("/santri/{santri}/ubah", ubah_santri::edit);
    route.post("/santri/{santri}/ubah", ubah_santri::update);
    route.get("/santri/{santri}/hapus", hapus_santri::create);
    route.post("/santri/{santri}/hapus", hapus_santri::store);
}

/// Laporan khusus Admin (AUTH-04, D-88); Laporan Daerah ada di grup umum dengan cakupan (D-55).
fn rute_laporan_pusat(route: &mut Router) {
    route.get("/laporan/pusat", laporan_pusat::ekspor);
    route.get("/laporan/penitipan", laporan_penitipan::ekspor);
}

/// Master kamar (KMR-01, D-77) dan riwayat penghuninya (KMR-02, D-87).
fn rute_kamar(route: &mut Router) {
    route.get("/kamar", kamar::index);
    route.get("/kamar/baru", kamar::create);
    route.post("/kamar", kamar::store);
    route.get("/kamar/{kamar}/ubah", kamar::edit);
    route.put("/kamar/{kamar}", kamar::update);
    route.post("/kamar/{kamar}/nonaktifkan", kamar::nonaktifkan);
    route.post("/kamar/{kamar}/aktifkan", kamar::aktifkan);
    route.get("/kamar/{kamar}/riwayat", riwayat_kamar::show);
    route.get("/kamar/{kamar}/riwayat/ekspor", laporan_kamar::ekspor);
}

/// Master loker dan jenis barang (TTP-05, D-77).
fn rute_penitipan(route: &mut Router) {
    route.get("/loker", loker::index);
    route.post("/loker", loker::store);
    route.get("/jenis-barang", jenis_barang::index);
    route.post("/jenis-barang", jenis_barang::store);
    route.get("/jenis-barang/{jenis}/ubah", jenis_barang::edit);
    route.put("/jenis-barang/{jenis}", jenis_barang::update);
}

/// Koreksi kedatangan (KED-04) dan kejadian penitipan (TTP-04), D-85.
fn rute_kedatangan(route: &mut Router) {
    route.get("/kedatangan/{kedatangan}/koreksi", koreksi_kedatangan::edit);
    route.post(
        "/kedatangan/{kedatangan}/koreksi",
        koreksi_kedatangan::update,
    );
    route.get("/penitipan/{penitipan}/kejadian", kejadian_penitipan::index);
    route.post("/penitipan/{penitipan}/kejadian", kejadian_penitipan::store);
}

/// Impor data lama (IMP-01 s.d. IMP-07).
fn rute_impor(route: &mut Router) {
    route.get("/impor", impor::index);
    route.post("/impor", impor::store);
    route.get("/impor/kabkota", pencocokan_kabkota::index);
    route.get("/impor/kabkota/{pencocokan}", pencocokan_kabkota::edit);
    route.post("/impor/kabkota/{pencocokan}", pencocokan_kabkota::update);
    route.get("/impor/{batch}", impor::show);
    route.post("/impor/{batch}/simpan", simpan_impor::store);
}

/// Perangkat pos dan token sinkronnya (AUTH-05, D-76).
fn rute_perangkat(route: &mut Router) {
    route.get("/perangkat", perangkat::index);
    route.get("/perangkat/baru", perangkat::create);
    route.post("/perangkat", perangkat::store);
    route.get("/perangkat/{perangkat}", perangkat::show);
    route.post("/perangkat/{perangkat}/cabut-token", token_perangkat::cabut);
    route.post(
        "/perangkat/{perangkat}/token-baru",
        token_perangkat::buat_baru,
    );
}

/// Kedatangan sebelumnya (SAN-06), keputusan calon duplikat (SAN-07), dan kartu santri (KRT-01,
/// OP-06), khusus Admin.
fn rute_santri_pusat(route: &mut Router) {
    route.get("/santri/{santri}/kartu", kartu_santri::show);
    route.post("/santri/{santri}/kartu/cetak", kartu_santri::cetak);
    let kedatangan = "/santri/{santri}/kedatangan-sebelumnya";
    route.get(kedatangan, kedatangan_sebelumnya::edit);
    route.post(kedatangan, kedatangan_sebelumnya::update);
    route.post("/santri/duplikat/{calon}/gabung", putuskan_duplikat::gabung);
    let bukan_duplikat = "/santri/duplikat/{calon}/bukan-duplikat";
    route.post(bukan_duplikat, putuskan_duplikat::tolak);
}
