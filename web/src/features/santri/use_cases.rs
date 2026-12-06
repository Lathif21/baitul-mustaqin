//! Use case santri.

mod buat_nomor_santri;
mod cari_santri;
mod daftarkan_santri;
mod lihat_foto_santri;

pub use buat_nomor_santri::{BuatNomorSantri, GagalBuatNomor};
pub use cari_santri::{CariSantri, LihatRingkasanSantri};
pub use daftarkan_santri::{
    DaftarkanSantri, GagalDaftarkanSantri, HasilPendaftaran, Pendaftar, PortPendaftaran,
};
pub use lihat_foto_santri::LihatFotoSantri;
