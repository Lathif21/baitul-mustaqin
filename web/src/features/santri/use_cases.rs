//! Use case santri.

mod buat_nomor_santri;
mod cari_santri;
mod daftarkan_santri;
mod galat_nik;
mod hapus_data_pribadi;
mod lengkapi_nik;
mod lihat_foto_santri;
mod lihat_ringkasan_beranda;
mod periksa_desa;
mod putuskan_calon_duplikat;
mod ubah_data_santri;
mod ubah_domisili;
mod ubah_kedatangan_sebelumnya;

pub use buat_nomor_santri::{BuatNomorSantri, GagalBuatNomor};
pub use cari_santri::{CariSantri, DaftarSantri, LihatProfilSantri};
pub use daftarkan_santri::{
    DaftarkanSantri, GagalDaftarkanSantri, HasilPendaftaran, Pendaftar, PortPendaftaran,
};
pub use hapus_data_pribadi::{GagalHapusSantri, HapusDataPribadi, HasilHapusSantri};
pub use lengkapi_nik::{
    GagalLengkapiNik, IsianLengkapiNik, LengkapiNik, LihatSantriUntukNik, PortLengkapiNik,
};
pub use lihat_foto_santri::LihatFotoSantri;
pub use lihat_ringkasan_beranda::{LihatRingkasanBeranda, PermintaanBeranda};
pub use putuskan_calon_duplikat::{
    GagalPutuskanDuplikat, KeputusanGabung, LihatCalonDuplikat, PutuskanCalonDuplikat,
};
pub use ubah_data_santri::{
    GagalUbahSantri, HasilUbahSantri, IsianUbahSantri, PortUbahSantri, UbahDataSantri,
};
pub use ubah_domisili::{
    GagalUbahDomisili, HasilPindah, IsianKoreksi, IsianPindah, Pelaku, UbahDomisili,
};
pub use ubah_kedatangan_sebelumnya::{
    GagalUbahKedatangan, IsianKedatangan, UbahKedatanganSebelumnya,
};
