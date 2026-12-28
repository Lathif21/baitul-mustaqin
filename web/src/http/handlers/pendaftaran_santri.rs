//! Rakitan use case pendaftaran santri dan terjemahan kode kesalahan isian santri ke pesan
//! formulir, juga untuk pindah domisili dan koreksi alamat (SAN-04).

use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::features::dpd::infrastructure::RepositoriDpdDatabase;
use crate::features::log::infrastructure::RepositoriLogDatabase;
use crate::features::nik::infrastructure::RepositoriPemilikNikDatabase;
use crate::features::nik::use_cases::ValidasiNik;
use crate::features::santri::domain::{BidangSantri, GalatBidang};
use crate::features::santri::infrastructure::{
    PenyimpanFotoDisk, RepositoriSantriDatabase, RepositoriUrutanNomorDatabase,
};
use crate::features::santri::use_cases::{
    BuatNomorSantri, DaftarkanSantri, GagalDaftarkanSantri, HasilPendaftaran, PortPendaftaran,
};
use crate::features::wilayah::infrastructure::RepositoriWilayahDatabase;

pub type DaftarkanSantriDatabase = DaftarkanSantri<
    RepositoriWilayahDatabase,
    RepositoriPemilikNikDatabase,
    RepositoriUrutanNomorDatabase,
    RepositoriDpdDatabase,
    RepositoriSantriDatabase,
    PenyimpanFotoDisk,
    RepositoriLogDatabase,
>;

pub fn daftarkan() -> DaftarkanSantriDatabase {
    DaftarkanSantri::new(PortPendaftaran {
        wilayah: RepositoriWilayahDatabase,
        validasi_nik: ValidasiNik::new(RepositoriWilayahDatabase, RepositoriPemilikNikDatabase),
        nomor: BuatNomorSantri::new(RepositoriUrutanNomorDatabase),
        dpd: RepositoriDpdDatabase,
        santri: RepositoriSantriDatabase,
        foto: PenyimpanFotoDisk,
        log: RepositoriLogDatabase,
    })
}

pub fn pesan_tersimpan(hasil: &HasilPendaftaran) -> String {
    format!("Santri tersimpan dengan nomor {}.", hasil.nomor.nilai())
}

/// Sesi flash berisi ID santri pemilik NIK yang terlihat oleh pengguna (NIK-02), agar formulir
/// menaut ke profilnya. Hanya UUID, tanpa NIK (PRIV-01).
pub const KUNCI_PEMILIK_NIK: &str = "pemilik_nik";

/// Galat isian kembali ke formulir per isian; galat lain diteruskan apa adanya (500).
pub fn galat_pendaftaran(galat: laravel::Error, session: &Session) -> laravel::Error {
    match galat.downcast_ref::<GagalDaftarkanSantri>() {
        Some(GagalDaftarkanSantri::Isian { galat, pemilik_nik }) => {
            if let Some(pemilik) = pemilik_nik {
                session.flash(KUNCI_PEMILIK_NIK, pemilik.clone());
            }
            isian_tidak_sah(galat).into()
        }
        Some(GagalDaftarkanSantri::Nomor(_)) => {
            let mut isian = InvalidInput::new();
            isian.add(BidangSantri::Desa.nama_isian(), PESAN_NOMOR_HABIS);
            isian.into()
        }
        Some(GagalDaftarkanSantri::TanpaPencatat | GagalDaftarkanSantri::Penyimpanan(_)) | None => {
            galat
        }
    }
}

const PESAN_NOMOR_HABIS: &str =
    "Nomor santri untuk kab/kota ini hari ini sudah habis (999). Daftarkan besok.";

/// Pesan-pesan satu isian digabung, agar formulir menampilkan semuanya (misalnya NIK-01).
pub fn isian_tidak_sah(galat: &[GalatBidang]) -> InvalidInput {
    let mut isian = InvalidInput::new();
    let mut bidang: Vec<BidangSantri> = galat.iter().map(|g| g.bidang).collect();
    bidang.dedup();
    for satu in bidang {
        let pesan: Vec<&str> = galat
            .iter()
            .filter(|g| g.bidang == satu)
            .map(|g| pesan(g.kode))
            .collect();
        isian.add(satu.nama_isian(), pesan.join(" "));
    }
    isian
}

fn pesan(kode: &str) -> &'static str {
    match kode {
        "nama_wajib" => "Nama wajib diisi.",
        "tempat_lahir_wajib" => "Tempat lahir wajib diisi.",
        "tanggal_lahir_di_masa_depan" => "Tanggal lahir tidak boleh setelah hari ini.",
        "no_hp_tidak_valid" => "No. HP harus nomor seluler Indonesia, misalnya 0812-3456-7890.",
        "email_tidak_valid" => "Email tidak valid.",
        "rt_tidak_valid" => "RT berupa 1–3 angka.",
        "rw_tidak_valid" => "RW berupa 1–3 angka.",
        "persetujuan_wajib" => "Persetujuan santri wajib dicatat.",
        "jenis_kelamin_saat_kedatangan_aktif" => {
            "Jenis kelamin tidak bisa diubah selama santri masih di pondok."
        }
        "tanggal_pindah_di_masa_depan" => "Tanggal pindah tidak boleh setelah hari ini.",
        "tanggal_pindah_sebelum_domisili_lama" => {
            "Tanggal pindah harus setelah domisili lama mulai berlaku."
        }
        kode => pesan_foto_wilayah_nik(kode),
    }
}

fn pesan_foto_wilayah_nik(kode: &str) -> &'static str {
    match kode {
        "foto_tidak_terbaca" => "Foto tidak terbaca. Pilih file JPG atau PNG.",
        "foto_bukan_3_4" => "Foto harus berbingkai 3:4. Crop ulang foto.",
        "foto_terlalu_besar" => "Foto terlalu besar: tinggi maksimal 800 px.",
        "foto_terlalu_kecil" => "Foto terlalu kecil: tinggi minimal 400 px.",
        "desa_tidak_ada" => "Pilih desa/kelurahan domisili.",
        "domisili_di_luar_wilayah" => "Domisili harus di kab/kota DPD Anda.",
        "nik_panjang_tidak_sah" => "NIK harus 15 atau 16 angka.",
        "nik_kecamatan_tidak_ada" => "Kode kecamatan di NIK tidak ada di data wilayah.",
        "nik_tanggal_lahir_tidak_cocok" => "Tanggal lahir di NIK tidak sama dengan tanggal lahir.",
        "nik_jenis_kelamin_tidak_cocok" => "Jenis kelamin di NIK tidak sama dengan jenis kelamin.",
        "nik_sudah_dipakai_di_wilayah" => {
            "NIK sudah dipakai santri lain di wilayah Anda. Buka profilnya lewat tautan di bawah."
        }
        "nik_sudah_dipakai" => "NIK sudah dipakai santri lain.",
        _ => "Isian tidak valid.",
    }
}
