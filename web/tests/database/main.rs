//! Tes adaptor database dan constraint PostgreSQL. Satu binary agar link cepat; setiap tes
//! memakai salinan database sendiri yang di-rollback di akhir tes.

mod aksi_perangkat;
mod aksi_pos;
mod aksi_scan;
mod akun;
mod bantuan;
mod beranda;
mod beranda_kedatangan;
mod calon_duplikat;
mod cari_santri;
mod dpd;
mod impor;
mod impor_ulang;
mod izin;
mod kamar;
mod kedatangan_profil;
mod kejadian_penitipan;
mod kelola_akun;
mod koreksi_kedatangan;
mod lengkapi_nik;
mod log;
mod nik;
mod nik_15_digit;
mod pencocokan_kabkota;
mod pendaftaran_santri;
mod penitipan;
mod perangkat;
mod profil_santri;
mod retensi_aksi;
mod santri;
mod sebelumnya_aksi;
mod simpan_impor;
mod sinkron;
mod tampilan;
mod ubah_domisili;
mod wilayah;
